// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Constant expression evaluator at `instance` sizes (enforcing `i32` bounds).

use std::collections::BTreeMap;

use crate::{AstTerm, CoreList, CoreShape, InstanceArg, PrintedDef, PrintedSpec, RustGenError};

const PROOF_PREFIX: &str = "Proof.Spec.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ConstVal {
    Int(i64),
    Bool(bool),
}

pub(super) struct ConstEnv<'a> {
    spec: &'a PrintedSpec,
    ints: BTreeMap<String, i64>,
    bools: BTreeMap<String, bool>,
}

impl<'a> ConstEnv<'a> {
    pub(super) fn new(
        spec: &'a PrintedSpec,
        shape: &CoreShape,
        core_list: &CoreList,
    ) -> Result<Self, RustGenError> {
        let fields = shape.constants().fields();
        if core_list.constructor() != shape.constants().constructor() {
            return Err(RustGenError::at(
                "core.txt",
                format!(
                    "expected constructor `{}`, got `{}`",
                    shape.constants().constructor(),
                    core_list.constructor()
                ),
            ));
        }
        if core_list.args().len() != fields.len() {
            return Err(RustGenError::at(
                "core.txt",
                format!(
                    "`{}` expects {} constant arguments, got {}",
                    shape.constants().constructor(),
                    fields.len(),
                    core_list.args().len()
                ),
            ));
        }
        let mut ints = BTreeMap::new();
        let mut bools = BTreeMap::new();
        for (field, arg) in fields.iter().zip(core_list.args()) {
            let is_z = matches!(field.ty(), AstTerm::Ident(t) if t == "Corelib.Numbers.BinNums.Z");
            let is_bool =
                matches!(field.ty(), AstTerm::Ident(t) if t == "Corelib.Init.Datatypes.bool");
            match (arg, is_z, is_bool) {
                (InstanceArg::Int(v), true, _) => {
                    let _prev = ints.insert(field.name().to_owned(), i64::from(*v));
                }
                (InstanceArg::Bool(b), _, true) => {
                    let _prev = bools.insert(field.name().to_owned(), *b);
                }
                _ => {
                    return Err(RustGenError::at(
                        "core.txt",
                        format!("argument type mismatch for constant `{}`", field.name()),
                    ));
                }
            }
        }
        Ok(Self { spec, ints, bools })
    }

    pub(super) fn ints(&self) -> &BTreeMap<String, i64> {
        &self.ints
    }

    pub(super) fn bools(&self) -> &BTreeMap<String, bool> {
        &self.bools
    }

    pub(super) fn eval_int(&self, place: &str, term: &AstTerm) -> Result<i64, RustGenError> {
        let val = self.eval(place, term, &BTreeMap::new(), 0)?;
        let ConstVal::Int(n) = val else {
            return Err(RustGenError::at(place, "expected an integer constant"));
        };
        if i32::try_from(n).is_err() {
            return Err(RustGenError::at(
                place,
                format!("constant `{n}` is past i32"),
            ));
        }
        Ok(n)
    }

    fn eval(
        &self,
        place: &str,
        term: &AstTerm,
        locals: &BTreeMap<String, ConstVal>,
        depth: usize,
    ) -> Result<ConstVal, RustGenError> {
        if depth >= 32 {
            return Err(RustGenError::at(
                place,
                "recursion depth exceeded evaluating constant",
            ));
        }
        match term {
            AstTerm::Int(n) => {
                if i32::try_from(*n).is_err() {
                    return Err(RustGenError::at(
                        place,
                        format!("numeral `{n}` is past i32"),
                    ));
                }
                Ok(ConstVal::Int(*n))
            }
            AstTerm::BigInt(_) => Err(RustGenError::at(
                place,
                "a numeral past 64 bits has no Rust counterpart",
            )),
            AstTerm::Bool(b) => Ok(ConstVal::Bool(*b)),
            AstTerm::Ident(name) => self.eval_ident(place, name, locals, depth),
            AstTerm::Let {
                name, value, body, ..
            } => {
                let val = self.eval(place, value, locals, depth + 1)?;
                let mut next = locals.clone();
                let _prev = next.insert(name.clone(), val);
                self.eval(place, body, &next, depth + 1)
            }
            AstTerm::App { head, args, .. } => self.eval_app(place, head, args, locals, depth),
            AstTerm::Match {
                scrutinee,
                branches,
                ..
            } => {
                let ConstVal::Bool(cond) = self.eval(place, scrutinee, locals, depth + 1)? else {
                    return Err(RustGenError::at(place, "unsupported match in constant"));
                };
                let want = if cond { "true" } else { "false" };
                let branch = branches
                    .iter()
                    .find(|b| b.constructor().rsplit('.').next() == Some(want))
                    .ok_or_else(|| RustGenError::at(place, "non-exhaustive bool match"))?;
                self.eval(place, branch.body(), locals, depth + 1)
            }
            AstTerm::Fun { .. }
            | AstTerm::Forall { .. }
            | AstTerm::Fix { .. }
            | AstTerm::Sort(_) => Err(RustGenError::at(place, "not a constant expression")),
        }
    }

    fn eval_ident(
        &self,
        place: &str,
        name: &str,
        locals: &BTreeMap<String, ConstVal>,
        depth: usize,
    ) -> Result<ConstVal, RustGenError> {
        if let Some(val) = locals.get(name) {
            return Ok(*val);
        }
        let short = name.strip_prefix(PROOF_PREFIX).unwrap_or(name);
        if let Some(n) = self.ints.get(short) {
            return Ok(ConstVal::Int(*n));
        }
        if let Some(b) = self.bools.get(short) {
            return Ok(ConstVal::Bool(*b));
        }
        if let Some(PrintedDef::Definition { body, .. }) = self.spec.get(short) {
            return self.eval(place, body, locals, depth + 1);
        }
        Err(RustGenError::at(
            place,
            format!("cannot evaluate constant `{name}`"),
        ))
    }

    fn eval_app(
        &self,
        place: &str,
        head: &AstTerm,
        args: &[crate::Arg],
        locals: &BTreeMap<String, ConstVal>,
        depth: usize,
    ) -> Result<ConstVal, RustGenError> {
        let AstTerm::Ident(name) = head else {
            return Err(RustGenError::at(place, "non-identifier constant call"));
        };
        if let Some(short) = name.strip_prefix(PROOF_PREFIX) {
            if let Some(val) = self.ints.get(short) {
                return Ok(ConstVal::Int(*val));
            }
            if let Some(val) = self.bools.get(short) {
                return Ok(ConstVal::Bool(*val));
            }
            if let Some(PrintedDef::Definition { body, .. }) = self.spec.get(short) {
                let (binders, inner) = peel_const_binders(body);
                if binders.len() != args.len() {
                    return Err(RustGenError::at(
                        place,
                        format!("arity mismatch evaluating constant `{short}`"),
                    ));
                }
                let mut next = BTreeMap::new();
                for (b, a) in binders.iter().zip(args) {
                    if matches!(b.ty(), AstTerm::Ident(t) if t == "Proof.Spec.Constants") {
                        continue;
                    }
                    let val = self.eval(place, a.term(), locals, depth + 1)?;
                    let _prev = next.insert(b.name().to_owned(), val);
                }
                return self.eval(place, inner, &next, depth + 1);
            }
        }
        match (name.as_str(), args) {
            ("Stdlib.ZArith.BinInt.Z.add", [a, b]) => {
                self.eval_int_bin(place, a.term(), b.term(), locals, depth, |x, y| {
                    x.checked_add(y)
                        .ok_or_else(|| RustGenError::at(place, "constant overflow in Z.add"))
                })
            }
            ("Stdlib.ZArith.BinInt.Z.sub", [a, b]) => {
                self.eval_int_bin(place, a.term(), b.term(), locals, depth, |x, y| {
                    x.checked_sub(y)
                        .ok_or_else(|| RustGenError::at(place, "constant overflow in Z.sub"))
                })
            }
            ("Stdlib.ZArith.BinInt.Z.div", [a, b]) => {
                self.eval_int_bin(place, a.term(), b.term(), locals, depth, |x, y| {
                    Ok(z_div_mod(x, y).0)
                })
            }
            ("Stdlib.ZArith.BinInt.Z.modulo", [a, b]) => {
                self.eval_int_bin(place, a.term(), b.term(), locals, depth, |x, y| {
                    Ok(z_div_mod(x, y).1)
                })
            }
            _ => Err(RustGenError::at(
                place,
                format!("unsupported constant operator `{name}`"),
            )),
        }
    }

    fn eval_int_bin(
        &self,
        place: &str,
        a: &AstTerm,
        b: &AstTerm,
        locals: &BTreeMap<String, ConstVal>,
        depth: usize,
        op: impl FnOnce(i64, i64) -> Result<i64, RustGenError>,
    ) -> Result<ConstVal, RustGenError> {
        let (ConstVal::Int(x), ConstVal::Int(y)) = (
            self.eval(place, a, locals, depth + 1)?,
            self.eval(place, b, locals, depth + 1)?,
        ) else {
            return Err(RustGenError::at(place, "expected integer operands"));
        };
        op(x, y).map(ConstVal::Int)
    }
}

fn peel_const_binders(mut term: &AstTerm) -> (Vec<crate::Binder>, &AstTerm) {
    let mut out = Vec::new();
    while let AstTerm::Fun { binders, body } = term {
        out.extend(binders.iter().cloned());
        term = body;
    }
    (out, term)
}

/// Floored Rocq `Z.div` and `Z.modulo` semantics across all four sign quadrants.
pub(super) fn z_div_mod(a: i64, b: i64) -> (i64, i64) {
    if b == 0 {
        return (0, a);
    }
    if a == i64::MIN && b == -1 {
        return (i64::MIN, 0);
    }
    let q = a / b;
    let r = a % b;
    if r != 0 && (r < 0) != (b < 0) {
        (q - 1, r + b)
    } else {
        (q, r)
    }
}
