// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Builtin, quantifier, and iterator lowering for cluster expressions.

use super::expr::{strip_outer_parens, ClusterExprCtx, LocalTy, EXEC_PREFIX, SPEC_PREFIX};
use super::{narrow_int_expr, rust_ident, to_i64_expr};
use crate::{Arg, AstTerm, FieldDomain, RustGenError};

impl ClusterExprCtx<'_> {
    pub(super) fn lower_app(
        &self,
        place: &str,
        head: &AstTerm,
        args: &[Arg],
    ) -> Result<String, RustGenError> {
        let AstTerm::Ident(qname) = head else {
            return Err(RustGenError::at(place, "non-ident app in cluster expr"));
        };
        if let Some(res) = self.try_lower_builtin(place, qname, args)? {
            return Ok(res);
        }
        if let Some(short) = qname.strip_prefix(EXEC_PREFIX) {
            return self.lower_exec_app(place, short, args);
        }
        if let Some(short) = qname.strip_prefix(SPEC_PREFIX) {
            return self.lower_spec_app(place, short, args);
        }
        Err(RustGenError::at(
            place,
            format!("unmapped cluster call `{qname}`"),
        ))
    }

    fn try_lower_builtin(
        &self,
        place: &str,
        qname: &str,
        args: &[Arg],
    ) -> Result<Option<String>, RustGenError> {
        if let Some(res) = self.try_lower_bool_int_builtin(place, qname, args)? {
            return Ok(Some(res));
        }
        self.try_lower_seq_set_builtin(place, qname, args)
    }

    fn try_lower_bool_int_builtin(
        &self,
        place: &str,
        qname: &str,
        args: &[Arg],
    ) -> Result<Option<String>, RustGenError> {
        let n = args.len();
        let res = match qname {
            "Corelib.Init.Datatypes.andb" if n == 2 => format!(
                "({} && {})",
                self.lower(place, args[0].term())?,
                self.lower(place, args[1].term())?
            ),
            "Corelib.Init.Datatypes.orb" if n == 2 => format!(
                "({} || {})",
                self.lower(place, args[0].term())?,
                self.lower(place, args[1].term())?
            ),
            "Corelib.Init.Datatypes.negb" if n == 1 => self.lower_negb(place, args[0].term())?,
            "Stdlib.Bool.Bool.eqb" | "Stdlib.ZArith.BinInt.Z.eqb" if n == 2 => format!(
                "({} == {})",
                strip_outer_parens(&self.lower(place, args[0].term())?),
                strip_outer_parens(&self.lower(place, args[1].term())?)
            ),
            "Stdlib.ZArith.BinInt.Z.leb" if n == 2 => format!(
                "({} <= {})",
                strip_outer_parens(&self.lower(place, args[0].term())?),
                strip_outer_parens(&self.lower(place, args[1].term())?)
            ),
            "Stdlib.ZArith.BinInt.Z.ltb" if n == 2 => format!(
                "({} < {})",
                strip_outer_parens(&self.lower(place, args[0].term())?),
                strip_outer_parens(&self.lower(place, args[1].term())?)
            ),
            "Stdlib.ZArith.BinInt.Z.add" if n == 2 => format!(
                "({} + {})",
                self.lower(place, args[0].term())?,
                self.lower(place, args[1].term())?
            ),
            "Stdlib.ZArith.BinInt.Z.sub" if n == 2 => format!(
                "({} - {})",
                self.lower(place, args[0].term())?,
                self.lower(place, args[1].term())?
            ),
            "Stdlib.ZArith.BinInt.Z.min" if n == 2 => format!(
                "std::cmp::min({}, {})",
                self.lower(place, args[0].term())?,
                self.lower(place, args[1].term())?
            ),
            "Corelib.Init.Datatypes.pair" if n >= 2 => format!(
                "({}, {})",
                self.lower(place, args[n - 2].term())?,
                self.lower(place, args[n - 1].term())?
            ),
            _ => return Ok(None),
        };
        Ok(Some(res))
    }

    fn try_lower_seq_set_builtin(
        &self,
        place: &str,
        qname: &str,
        args: &[Arg],
    ) -> Result<Option<String>, RustGenError> {
        let n = args.len();
        let res = match qname {
            "Stdlib.Lists.List.forallb" if n >= 2 => {
                self.lower_quant(place, "all", args[n - 2].term(), args[n - 1].term())?
            }
            "Stdlib.Lists.List.existsb" if n >= 2 => {
                self.lower_quant(place, "any", args[n - 2].term(), args[n - 1].term())?
            }
            "UltraState.Majority.majb" if n == 2 => self.lower_majb(place, args)?,
            "UltraState.Sequences.len" if n >= 1 => format!(
                "i64::try_from({}.len()).unwrap_or(i64::MAX)",
                self.lower(place, args[n - 1].term())?
            ),
            "UltraState.Sequences.elt" if n >= 3 => self.lower_seq_elt(place, args)?,
            "Corelib.Init.Datatypes.app" if n >= 2 => {
                let lhs = self.lower(place, args[n - 2].term())?;
                let rhs = self.lower_app_rhs_slice(place, args[n - 1].term())?;
                format!("concat_vec(&{lhs}, {rhs})")
            }
            "Corelib.Init.Datatypes.cons" if n >= 2 => {
                let head_e = self.lower(place, args[n - 2].term())?;
                if is_nil_term(args[n - 1].term()) {
                    format!("vec![{head_e}]")
                } else {
                    let tail_e = self.lower(place, args[n - 1].term())?;
                    format!("concat_vec(&[{head_e}], &{tail_e})")
                }
            }
            "Corelib.Lists.ListDef.map" if n >= 2 => {
                let iter = self.lower_iter(place, args[n - 1].term())?;
                let AstTerm::Fun { binders, body } = args[n - 2].term() else {
                    return Err(RustGenError::at(place, "expected inline fun in map"));
                };
                let v = rust_ident(binders[0].name());
                let b_e = self
                    .with_local(binders[0].name(), v.clone(), LocalTy::Int)
                    .lower(place, body)?;
                format!(
                    "{iter}.map(|{v}| {}).collect::<Vec<_>>()",
                    strip_outer_parens(&b_e)
                )
            }
            "UltraState.Finite.pair_eqb" if n >= 4 => {
                let p = self.lower(place, args[n - 2].term())?;
                let q = self.lower(place, args[n - 1].term())?;
                format!("({p} == {q})")
            }
            "UltraState.Finite.mem" if n == 2 => {
                let set = self.lower(place, args[0].term())?;
                let x = self.lower(place, args[1].term())?;
                format!("u32::try_from({x}).ok().filter(|&b| b < 64).is_some_and(|b| ({set} & (1_u64 << b)) != 0)")
            }
            _ => return Ok(None),
        };
        Ok(Some(res))
    }

    fn lower_seq_elt(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let n = args.len();
        let d = self.lower(place, args[n - 3].term())?;
        let s = self.lower(place, args[n - 2].term())?;
        let i = self.lower(place, args[n - 1].term())?;
        let is_z = !matches!(args[n - 3].term(), AstTerm::App { head, .. } if matches!(head.as_ref(), AstTerm::Ident(h) if h.ends_with("mkCommitment")));
        if is_z {
            let def = narrow_int_expr(self.crate_name, &d, self.domains);
            let raw = format!("{}::seq_elt({def}, {s}.as_slice(), {i})", self.crate_name);
            Ok(to_i64_expr(
                &raw,
                &FieldDomain::IntRange {
                    lo: 0,
                    hi: 0,
                    extra: None,
                },
                self.domains,
            ))
        } else {
            Ok(format!(
                "{{ let idx = ({i}).checked_sub(1).and_then(|v| usize::try_from(v).ok()); idx.and_then(|k| {s}.get(k).copied()).unwrap_or({d}) }}"
            ))
        }
    }

    fn lower_app_rhs_slice(&self, place: &str, term: &AstTerm) -> Result<String, RustGenError> {
        if let AstTerm::App { head, args, .. } = term {
            if let AstTerm::Ident(h) = head.as_ref() {
                if h == "Corelib.Init.Datatypes.cons"
                    && args.len() >= 2
                    && is_nil_term(args[args.len() - 1].term())
                {
                    let x = self.lower(place, args[args.len() - 2].term())?;
                    return Ok(format!("&[{x}]"));
                }
            }
        }
        Ok(format!("&{}", self.lower(place, term)?))
    }

    fn lower_iter(&self, place: &str, term: &AstTerm) -> Result<String, RustGenError> {
        if let AstTerm::App { head, args, .. } = term {
            if let AstTerm::Ident(h) = head.as_ref() {
                if h == "UltraState.Majority.members" && args.len() == 1 {
                    let n = self.lower(place, args[0].term())?;
                    return Ok(format!("(0_i64..{n})"));
                }
                if h == "UltraState.Ranges.zr" && args.len() == 2 {
                    let lo = self.lower(place, args[0].term())?;
                    let hi = self.lower(place, args[1].term())?;
                    return Ok(format!("({lo}..={hi})"));
                }
                if h == "UltraState.Finite.subsets" && args.len() == 1 {
                    let n = self.schema.node_count();
                    if n >= 64 {
                        return Err(RustGenError::at(
                            place,
                            format!("subsets over {n} nodes exceeds 64-bit mask"),
                        ));
                    }
                    return Ok(format!("(0_u64..(1_u64 << {n}))"));
                }
            }
        }
        let s = self.lower(place, term)?;
        Ok(format!("{s}.iter().copied()"))
    }

    fn lower_quant(
        &self,
        place: &str,
        method: &str,
        pred: &AstTerm,
        list: &AstTerm,
    ) -> Result<String, RustGenError> {
        let iter = self.lower_iter(place, list)?;
        if let AstTerm::App { head, args, .. } = pred {
            if let AstTerm::Ident(h) = head.as_ref() {
                if h == "Stdlib.ZArith.BinInt.Z.eqb" && args.len() == 1 {
                    let target = self.lower(place, args[0].term())?;
                    return Ok(format!("{iter}.{method}(|item| item == {target})"));
                }
                if h == "UltraState.Finite.pair_eqb" && args.len() >= 3 {
                    let target = self.lower(place, args[args.len() - 1].term())?;
                    return Ok(format!("{iter}.{method}(|item| item == {target})"));
                }
            }
        }
        let AstTerm::Fun { binders, body } = pred else {
            return Err(RustGenError::at(place, "expected inline fun in quant"));
        };
        let bname = binders[0].name();
        let v = rust_ident(bname);
        let b_ty = if matches!(list, AstTerm::App { head, .. } if matches!(head.as_ref(), AstTerm::Ident(h) if h == "UltraState.Finite.subsets"))
        {
            LocalTy::Set(0, i64::try_from(self.schema.node_count()).unwrap_or(1) - 1)
        } else {
            LocalTy::Int
        };
        let body_e = self.with_local(bname, v.clone(), b_ty).lower(place, body)?;
        Ok(format!(
            "{iter}.{method}(|{v}| {})",
            strip_outer_parens(&body_e)
        ))
    }

    fn lower_negb(&self, place: &str, arg: &AstTerm) -> Result<String, RustGenError> {
        if let AstTerm::App { head, args, .. } = arg {
            if let AstTerm::Ident(h) = head.as_ref() {
                if h == "Corelib.Init.Datatypes.negb" && args.len() == 1 {
                    return self.lower(place, args[0].term());
                }
                if (h == "Stdlib.ZArith.BinInt.Z.eqb" || h == "Stdlib.Bool.Bool.eqb")
                    && args.len() == 2
                {
                    let a = self.lower(place, args[0].term())?;
                    let b = self.lower(place, args[1].term())?;
                    return Ok(format!(
                        "({} != {})",
                        strip_outer_parens(&a),
                        strip_outer_parens(&b)
                    ));
                }
            }
        }
        let inner = self.lower(place, arg)?;
        Ok(format!("!{}", wrap_unary(&inner)))
    }

    fn lower_majb(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let n = self.lower(place, args[0].term())?;
        if let AstTerm::App {
            head, args: margs, ..
        } = args[1].term()
        {
            if let AstTerm::Ident(h) = head.as_ref() {
                if h == "UltraState.Finite.mem" && margs.len() == 1 {
                    let mask = self.lower(place, margs[0].term())?;
                    return Ok(format!("(({n}) < 2 * i64::from(({mask}).count_ones()))"));
                }
            }
        }
        Err(RustGenError::at(
            place,
            "unsupported majb predicate in cluster expr",
        ))
    }
}

fn is_nil_term(term: &AstTerm) -> bool {
    matches!(term, AstTerm::Ident(t) if t == "Corelib.Init.Datatypes.nil")
        || matches!(term, AstTerm::App { head, .. } if matches!(head.as_ref(), AstTerm::Ident(t) if t == "Corelib.Init.Datatypes.nil"))
}

fn wrap_unary(s: &str) -> String {
    if (s.starts_with('(') && strip_outer_parens(s).len() + 2 <= s.len())
        || s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b':'))
    {
        s.to_owned()
    } else {
        format!("({s})")
    }
}
