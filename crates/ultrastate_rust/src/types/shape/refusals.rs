// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Enforcement of the 11 unsupported Rocq constructs and the 31 named Rocq function allowlist.

use crate::{AstTerm, PrintedDef, PrintedInductive, PrintedRecord, PrintedSpec, RustGenError};

/// The 31 named Rocq functions with built-in Rust counterparts (verified in Rocq 9.3.1).
pub const NAMED_ROCQ_FUNCTIONS: [&str; 31] = [
    // 4 Bool
    "Corelib.Init.Datatypes.andb",
    "Corelib.Init.Datatypes.orb",
    "Corelib.Init.Datatypes.negb",
    "Stdlib.Bool.Bool.eqb",
    // 7 Z
    "Stdlib.ZArith.BinInt.Z.add",
    "Stdlib.ZArith.BinInt.Z.sub",
    "Stdlib.ZArith.BinInt.Z.div",
    "Stdlib.ZArith.BinInt.Z.modulo",
    "Stdlib.ZArith.BinInt.Z.eqb",
    "Stdlib.ZArith.BinInt.Z.leb",
    "Stdlib.ZArith.BinInt.Z.ltb",
    // 8 List
    "Corelib.Init.Datatypes.nil",
    "Corelib.Init.Datatypes.cons",
    "Corelib.Init.Datatypes.app",
    "Corelib.Lists.ListDef.map",
    "Stdlib.Lists.List.filter",
    "Stdlib.Lists.List.forallb",
    "Stdlib.Lists.List.existsb",
    "Stdlib.Lists.List.flat_map",
    // 12 UltraState lib/
    "UltraState.Update.upd",
    "UltraState.Ranges.zr",
    "UltraState.Ranges.choose",
    "UltraState.Majority.members",
    "UltraState.Majority.card",
    "UltraState.Majority.majb",
    "UltraState.Majority.subsetb",
    "UltraState.Sequences.len",
    "UltraState.Sequences.elt",
    "UltraState.Sequences.nilb",
    "UltraState.Tables.tabulate",
    "UltraState.Tables.look",
];

/// Returns `true` if `qname` is one of the 31 named Rocq functions.
#[must_use]
pub fn is_named_rocq_function(qname: &str) -> bool {
    NAMED_ROCQ_FUNCTIONS.contains(&qname)
}

const UNSUPPORTED_TYPES: [(&str, &str); 4] = [
    ("Corelib.Init.Datatypes.nat", "nat"),
    ("Corelib.Init.Datatypes.option", "option"),
    ("Corelib.Init.Datatypes.prod", "prod"),
    ("Stdlib.Strings.String.string", "string"),
];

const ALLOWED_VALUE_CTORS: [&str; 9] = [
    "Corelib.Init.Datatypes.bool",
    "Corelib.Init.Datatypes.true",
    "Corelib.Init.Datatypes.false",
    "Corelib.Init.Datatypes.list",
    "Corelib.Numbers.BinNums.Z",
    "Corelib.Numbers.BinNums.Z0",
    "Corelib.Numbers.BinNums.Zpos",
    "Corelib.Numbers.BinNums.Zneg",
    "Corelib.Numbers.BinNums.xH",
];

const ALLOWED_PROP_SYMS: [&str; 12] = [
    "Corelib.Init.Logic.and",
    "Corelib.Init.Logic.or",
    "Corelib.Init.Logic.eq",
    "Corelib.Init.Logic.True",
    "Corelib.Init.Logic.False",
    "Corelib.Init.Logic.not",
    "Stdlib.ZArith.BinInt.Z.le",
    "Stdlib.ZArith.BinInt.Z.lt",
    "Stdlib.Lists.List.In",
    "UltraState.Majority.Member",
    "UltraState.Finite.SubsetOf",
    "UltraState.Tables.is_table",
];

const PROOF_PREFIX: &str = "Proof.Spec.";

pub(super) fn check_all_defs(spec: &PrintedSpec) -> Result<(), RustGenError> {
    for (_name, def) in spec.iter() {
        match def {
            PrintedDef::Record(record) => check_record(spec, record)?,
            PrintedDef::Inductive(ind) => check_inductive(spec, ind)?,
            PrintedDef::Definition { .. } => {}
        }
    }
    for (name, def) in spec.iter() {
        if let PrintedDef::Definition { body, ty, .. } = def {
            let is_prop_def = returns_prop(ty) || name == "Assumptions" || name == "NodeEq";
            check_term(spec, name, body, is_prop_def)?;
            check_term(spec, name, ty, true)?;
        }
    }
    Ok(())
}

fn check_record(spec: &PrintedSpec, record: &PrintedRecord) -> Result<(), RustGenError> {
    let place = record.name();
    if !record.params().is_empty() {
        return Err(RustGenError::at(
            place,
            "a type with parameters has no Rust counterpart",
        ));
    }
    if record.sort() != "Set" {
        return Err(RustGenError::at(
            place,
            "a type that is no `Set` has no Rust counterpart",
        ));
    }
    for field in record.fields() {
        check_term(spec, place, field.ty(), false)?;
    }
    Ok(())
}

fn check_inductive(spec: &PrintedSpec, ind: &PrintedInductive) -> Result<(), RustGenError> {
    let place = ind.name();
    if ind.is_coinductive() {
        return Err(RustGenError::at(
            place,
            "a `CoInductive` has no Rust counterpart",
        ));
    }
    if !ind.params().is_empty() {
        return Err(RustGenError::at(
            place,
            "a type with parameters has no Rust counterpart",
        ));
    }
    if ind.sort() != "Set" {
        return Err(RustGenError::at(
            place,
            "a type that is no `Set` has no Rust counterpart",
        ));
    }
    let self_qname = format!("{PROOF_PREFIX}{place}");
    for variant in ind.variants() {
        for param in variant.params() {
            let mut idents = Vec::new();
            param.ty().collect_idents(&mut idents);
            if idents.iter().any(|id| id == &self_qname) {
                return Err(RustGenError::at(
                    place,
                    "a recursive type has no Rust counterpart",
                ));
            }
            check_term(spec, place, param.ty(), false)?;
        }
    }
    Ok(())
}

fn returns_prop(ty: &AstTerm) -> bool {
    match ty {
        AstTerm::Sort(sort) => sort == "Prop",
        AstTerm::Forall { body, .. } => returns_prop(body),
        AstTerm::Ident(_)
        | AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::App { .. }
        | AstTerm::Fun { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. } => false,
    }
}

fn check_term(
    spec: &PrintedSpec,
    place: &str,
    term: &AstTerm,
    allow_prop: bool,
) -> Result<(), RustGenError> {
    match term {
        AstTerm::BigInt(_) => Err(RustGenError::at(
            place,
            "a numeral past 64 bits has no Rust counterpart",
        )),
        AstTerm::Fix { .. } => Err(RustGenError::at(place, "`fix` has no Rust counterpart")),
        AstTerm::Sort(sort) if sort == "Prop" && !allow_prop => Err(RustGenError::at(
            place,
            "a proposition has no Rust counterpart",
        )),
        AstTerm::Sort(_) | AstTerm::Int(_) | AstTerm::Bool(_) => Ok(()),
        AstTerm::Ident(name) => check_ident(spec, place, name, allow_prop),
        AstTerm::App { head, args, .. } => check_app(spec, place, head, args, allow_prop),
        AstTerm::Fun { binders, body } | AstTerm::Forall { binders, body } => {
            for binder in binders {
                check_term(spec, place, binder.ty(), allow_prop)?;
            }
            check_term(spec, place, body, allow_prop)
        }
        AstTerm::Let {
            ty, value, body, ..
        } => {
            if let Some(ty) = ty {
                check_term(spec, place, ty, allow_prop)?;
            }
            check_term(spec, place, value, allow_prop)?;
            check_term(spec, place, body, allow_prop)
        }
        AstTerm::Match {
            scrutinee,
            has_as,
            ret,
            branches,
        } => {
            if *has_as {
                return Err(RustGenError::at(
                    place,
                    "a `match` with `as` has no Rust counterpart",
                ));
            }
            check_term(spec, place, scrutinee, allow_prop)?;
            if let Some(ret) = ret {
                check_term(spec, place, ret, allow_prop)?;
            }
            for branch in branches {
                check_term(spec, place, branch.body(), allow_prop)?;
            }
            Ok(())
        }
    }
}

fn check_app(
    spec: &PrintedSpec,
    place: &str,
    head: &AstTerm,
    args: &[crate::Arg],
    allow_prop: bool,
) -> Result<(), RustGenError> {
    if matches!(head, AstTerm::Fun { .. }) {
        return Err(RustGenError::at(
            place,
            "an applied `fun` has no Rust counterpart",
        ));
    }
    if matches!(head, AstTerm::Match { .. }) {
        return Err(RustGenError::at(
            place,
            "an applied `match` has no Rust counterpart",
        ));
    }
    if matches!(head, AstTerm::Let { .. }) {
        return Err(RustGenError::at(
            place,
            "an applied `let` has no Rust counterpart",
        ));
    }
    check_term(spec, place, head, allow_prop)?;
    for arg in args {
        check_term(spec, place, arg.term(), allow_prop)?;
    }
    Ok(())
}

fn check_ident(
    spec: &PrintedSpec,
    place: &str,
    name: &str,
    allow_prop: bool,
) -> Result<(), RustGenError> {
    if !name.contains('.') {
        return Ok(());
    }
    for (qname, short) in UNSUPPORTED_TYPES {
        if name == qname {
            return Err(RustGenError::at(
                place,
                format!("the type `{short}` has no Rust counterpart"),
            ));
        }
    }
    if let Some(short) = name.strip_prefix(PROOF_PREFIX) {
        if !allow_prop {
            if let Some(PrintedDef::Definition { ty, .. }) = spec.get(short) {
                if returns_prop(ty) {
                    return Err(RustGenError::at(
                        place,
                        "a proposition has no Rust counterpart",
                    ));
                }
            }
        }
        return Ok(());
    }
    if is_named_rocq_function(name) || ALLOWED_VALUE_CTORS.contains(&name) {
        return Ok(());
    }
    if ALLOWED_PROP_SYMS.contains(&name) {
        if allow_prop {
            return Ok(());
        }
        return Err(RustGenError::at(
            place,
            "a proposition has no Rust counterpart",
        ));
    }
    Err(RustGenError::at(
        place,
        format!("`{name}` has no Rust counterpart"),
    ))
}
