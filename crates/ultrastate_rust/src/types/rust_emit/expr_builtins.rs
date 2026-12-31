// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Lowers Bool, `Z`, and list core Rocq builtins with precedence-safe parenthesization.

use super::expr::LowerCtx;
use super::expr_kind::ValKind;
use crate::{Arg, AstTerm, FieldDomain, RustGenError};

fn is_binary_or_compound(term: &AstTerm) -> bool {
    match term {
        AstTerm::Let { .. } | AstTerm::Match { .. } => true,
        AstTerm::App { head, .. } => {
            if let AstTerm::Ident(q) = head.as_ref() {
                matches!(
                    q.as_str(),
                    "Corelib.Init.Datatypes.andb"
                        | "Corelib.Init.Datatypes.orb"
                        | "Corelib.Init.Datatypes.negb"
                        | "Stdlib.Bool.Bool.eqb"
                        | "Stdlib.ZArith.BinInt.Z.add"
                        | "Stdlib.ZArith.BinInt.Z.sub"
                        | "Stdlib.ZArith.BinInt.Z.eqb"
                        | "Stdlib.ZArith.BinInt.Z.leb"
                        | "Stdlib.ZArith.BinInt.Z.ltb"
                ) || q.ends_with("_eqb")
            } else {
                false
            }
        }
        AstTerm::Ident(_)
        | AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => false,
    }
}

fn paren_child(term: &AstTerm, rendered: String) -> String {
    if is_binary_or_compound(term) {
        format!("({rendered})")
    } else {
        rendered
    }
}

impl LowerCtx<'_> {
    pub(super) fn try_lower_builtin(
        &self,
        place: &str,
        qname: &str,
        args: &[Arg],
    ) -> Result<Option<String>, RustGenError> {
        let lower_arg = |t: &AstTerm, exp: Option<ValKind>| {
            self.with_expected(exp)
                .lower(place, t)
                .map(|r| paren_child(t, r))
        };
        let out = match qname {
            "Corelib.Init.Datatypes.andb" if args.len() == 2 => format!(
                "{} && {}",
                lower_arg(args[0].term(), Some(ValKind::Bool))?,
                lower_arg(args[1].term(), Some(ValKind::Bool))?
            ),
            "Corelib.Init.Datatypes.orb" if args.len() == 2 => format!(
                "{} || {}",
                lower_arg(args[0].term(), Some(ValKind::Bool))?,
                lower_arg(args[1].term(), Some(ValKind::Bool))?
            ),
            "Corelib.Init.Datatypes.negb" if args.len() == 1 => {
                format!("!{}", lower_arg(args[0].term(), Some(ValKind::Bool))?)
            }
            "Stdlib.Bool.Bool.eqb" | "Stdlib.ZArith.BinInt.Z.eqb" if args.len() == 2 => {
                let exp = if qname.contains("Bool") {
                    ValKind::Bool
                } else {
                    ValKind::Int
                };
                format!(
                    "{} == {}",
                    lower_arg(args[0].term(), Some(exp.clone()))?,
                    lower_arg(args[1].term(), Some(exp))?
                )
            }
            "Stdlib.ZArith.BinInt.Z.add" if args.len() == 2 => format!(
                "{} + {}",
                lower_arg(args[0].term(), Some(ValKind::Int))?,
                lower_arg(args[1].term(), Some(ValKind::Int))?
            ),
            "Stdlib.ZArith.BinInt.Z.sub" if args.len() == 2 => format!(
                "{} - {}",
                lower_arg(args[0].term(), Some(ValKind::Int))?,
                lower_arg(args[1].term(), Some(ValKind::Int))?
            ),
            "Stdlib.ZArith.BinInt.Z.div" if args.len() == 2 => format!(
                "crate::ops::z_div({}, {})",
                self.with_expected(Some(ValKind::Int))
                    .lower(place, args[0].term())?,
                self.with_expected(Some(ValKind::Int))
                    .lower(place, args[1].term())?
            ),
            "Stdlib.ZArith.BinInt.Z.modulo" if args.len() == 2 => format!(
                "crate::ops::z_mod({}, {})",
                self.with_expected(Some(ValKind::Int))
                    .lower(place, args[0].term())?,
                self.with_expected(Some(ValKind::Int))
                    .lower(place, args[1].term())?
            ),
            "Stdlib.ZArith.BinInt.Z.leb" if args.len() == 2 => format!(
                "{} <= {}",
                lower_arg(args[0].term(), Some(ValKind::Int))?,
                lower_arg(args[1].term(), Some(ValKind::Int))?
            ),
            "Stdlib.ZArith.BinInt.Z.ltb" if args.len() == 2 => format!(
                "{} < {}",
                lower_arg(args[0].term(), Some(ValKind::Int))?,
                lower_arg(args[1].term(), Some(ValKind::Int))?
            ),
            "UltraState.Update.upd" => return self.lower_set_upd(place, args),
            _ => return self.try_lower_list_builtin(place, qname, args),
        };
        Ok(Some(out))
    }

    fn lower_set_upd(&self, place: &str, args: &[Arg]) -> Result<Option<String>, RustGenError> {
        let Some(ValKind::Domain(FieldDomain::Set { lo, hi })) = &self.expected else {
            return Ok(None);
        };
        if args.len() < 3 {
            return Err(RustGenError::at(place, "malformed `upd` on set"));
        }
        let n = args.len();
        let w = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
        let base = self
            .with_expected(self.expected.clone())
            .lower(place, args[n - 3].term())?;
        let key = self
            .with_expected(Some(ValKind::Int))
            .lower(place, args[n - 2].term())?;
        let val_term = args[n - 1].term();
        let expr = if super::expr_kind::is_const_true(val_term) {
            format!("{base}.with({lo}, {w}, {key})")
        } else if super::expr_kind::is_const_false(val_term) {
            format!("{base}.without({lo}, {w}, {key})")
        } else {
            let val = self
                .with_expected(Some(ValKind::Bool))
                .lower(place, val_term)?;
            format!("{base}.set_to({lo}, {w}, {key}, {val})")
        };
        Ok(Some(expr))
    }

    pub(super) fn lower_cons(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let n = args.len();
        if n < 2 {
            return Err(RustGenError::at(place, "malformed `cons`"));
        }
        if self.domains.max_out_len() <= 1 && matches!(self.expected, Some(ValKind::NodeOut)) {
            let h = self.with_expected(None).lower(place, args[n - 2].term())?;
            return Ok(format!("Some({h})"));
        }
        let elem_exp = match &self.expected {
            Some(ValKind::Domain(crate::FieldDomain::Seq { elem, .. })) => Some((
                elem.as_ref().clone(),
                ValKind::Domain(elem.as_ref().clone()),
            )),
            Some(
                ValKind::Int
                | ValKind::Bool
                | ValKind::Node
                | ValKind::NodeOut
                | ValKind::Unknown
                | ValKind::Domain(_),
            )
            | None => None,
        };
        let h_raw = self
            .with_expected(elem_exp.as_ref().map(|(_, vk)| vk.clone()))
            .lower(place, args[n - 2].term())?;
        let h = match &elem_exp {
            Some((dom, _)) => super::expr_kind::maybe_narrow(&h_raw, dom),
            None => h_raw,
        };
        let t = self.lower(place, args[n - 1].term())?;
        Ok(format!("{t}.push_front({h})"))
    }

    pub(super) fn lower_list_app(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let n = args.len();
        if n < 2 {
            return Err(RustGenError::at(place, "malformed `app`"));
        }
        let a = self.lower(place, args[n - 2].term())?;
        let b = self.lower(place, args[n - 1].term())?;
        if self.domains.max_out_len() <= 1 && matches!(self.expected, Some(ValKind::NodeOut)) {
            return Ok(format!("match ({a}) {{ Some(x) => Some(x), None => {b} }}"));
        }
        Ok(format!(
            "{b}.as_slice().iter().copied().fold({a}, |acc, item| acc.push(item))"
        ))
    }
}
