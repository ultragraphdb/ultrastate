// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Evaluates constant record definitions used as absent sentinels for `OptRecord` types.

use std::collections::BTreeMap;

use crate::{AstTerm, CoreDomains, PrintedDef, PrintedSpec, RustGenError};

const PROOF_PREFIX: &str = "Proof.Spec.";

/// Evaluated literal value for a field of a constant record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ConstVal {
    Int(i64),
    Bool(bool),
    Enum(String, String),
    Record(String, BTreeMap<String, ConstVal>),
}

impl ConstVal {
    /// Formats this constant as a Rust expression inside the emitted crate (optionally prefixed
    /// with `{crate_name}::` for `src/bin/check.rs`).
    pub(crate) fn to_rust_expr(
        &self,
        domains: &CoreDomains,
        crate_prefix: &str,
    ) -> Result<String, RustGenError> {
        match self {
            Self::Int(n) => Ok(if *n == i64::MIN {
                "i64::MIN".to_owned()
            } else {
                format!("{n}")
            }),
            Self::Bool(b) => Ok(if *b { "true" } else { "false" }.to_owned()),
            Self::Enum(ind, ctor) => Ok(format!(
                "{crate_prefix}{ind}::{}",
                domains.names().rust_variant(ind, ctor)
            )),
            Self::Record(name, fields) => {
                let order = domains.record_fields(name).ok_or_else(|| {
                    RustGenError::at(name, "missing record fields in absent const")
                })?;
                let mut parts = Vec::with_capacity(order.len());
                for (f, _) in order {
                    let v = fields.get(f).ok_or_else(|| {
                        RustGenError::at(name, format!("absent constant missing field `{f}`"))
                    })?;
                    let expr = v.to_rust_expr(domains, crate_prefix)?;
                    if crate_prefix.is_empty() {
                        parts.push(format!("{}: {expr}", domains.names().rust_field(name, f)));
                    } else {
                        parts.push(expr);
                    }
                }
                if crate_prefix.is_empty() {
                    Ok(format!("{name} {{ {} }}", parts.join(", ")))
                } else {
                    Ok(format!(
                        "{crate_prefix}{name}::try_new({}).unwrap_or({crate_prefix}{name}::FILL)",
                        parts.join(", ")
                    ))
                }
            }
        }
    }
}

/// Evaluates `absent_const` into a map from Rocq field name to [`ConstVal`] for `record_name`.
pub(crate) fn eval_record_const_fields(
    spec: &PrintedSpec,
    domains: &CoreDomains,
    record_name: &str,
    absent_const: &str,
) -> Result<BTreeMap<String, ConstVal>, RustGenError> {
    let val = eval_term(
        spec,
        domains,
        &AstTerm::Ident(format!("{PROOF_PREFIX}{absent_const}")),
        0,
    )?;
    let ConstVal::Record(found, fields) = val else {
        return Err(RustGenError::at(
            record_name,
            format!("absent constant `{absent_const}` does not evaluate to a record"),
        ));
    };
    if found != record_name {
        return Err(RustGenError::at(
            record_name,
            format!("absent constant `{absent_const}` has record type `{found}`"),
        ));
    }
    Ok(fields)
}

fn eval_term(
    spec: &PrintedSpec,
    domains: &CoreDomains,
    term: &AstTerm,
    depth: usize,
) -> Result<ConstVal, RustGenError> {
    if depth > 32 {
        return Err(RustGenError::new(
            "absent constant evaluation exceeded depth limit",
        ));
    }
    match term {
        AstTerm::Int(n) => Ok(ConstVal::Int(*n)),
        AstTerm::Bool(b) => Ok(ConstVal::Bool(*b)),
        AstTerm::Ident(name) => eval_ident(spec, domains, name, depth),
        AstTerm::App { head, args, .. } => eval_app(spec, domains, head, args, depth),
        AstTerm::BigInt(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => Err(RustGenError::new(format!(
            "unsupported term in absent constant: `{term:?}`"
        ))),
    }
}

fn eval_ident(
    spec: &PrintedSpec,
    domains: &CoreDomains,
    name: &str,
    depth: usize,
) -> Result<ConstVal, RustGenError> {
    if name == "Corelib.Init.Datatypes.true" {
        return Ok(ConstVal::Bool(true));
    }
    if name == "Corelib.Init.Datatypes.false" {
        return Ok(ConstVal::Bool(false));
    }
    let Some(short) = name.strip_prefix(PROOF_PREFIX) else {
        return Err(RustGenError::new(format!(
            "unmapped identifier `{name}` in absent constant"
        )));
    };
    if let Some(&n) = domains.const_ints().get(short) {
        return Ok(ConstVal::Int(n));
    }
    if let Some(&b) = domains.const_bools().get(short) {
        return Ok(ConstVal::Bool(b));
    }
    for (ind, vars) in domains.all_enums() {
        if vars.iter().any(|v| v == short) {
            return Ok(ConstVal::Enum(ind.clone(), short.to_owned()));
        }
    }
    if let Some(PrintedDef::Definition { body, .. }) = spec.get(short) {
        let mut inner = body;
        while let AstTerm::Fun { binders, body: nxt } = inner {
            if binders
                .first()
                .is_some_and(|b| matches!(b.ty(), AstTerm::Ident(t) if t == "Proof.Spec.Constants"))
            {
                inner = nxt;
            } else {
                return Err(RustGenError::new(format!(
                    "absent constant `{name}` takes non-Constants arguments"
                )));
            }
        }
        return eval_term(spec, domains, inner, depth + 1);
    }
    Err(RustGenError::new(format!(
        "cannot evaluate absent constant identifier `{name}`"
    )))
}

fn eval_app(
    spec: &PrintedSpec,
    domains: &CoreDomains,
    head: &AstTerm,
    args: &[crate::Arg],
    depth: usize,
) -> Result<ConstVal, RustGenError> {
    let AstTerm::Ident(qname) = head else {
        return Err(RustGenError::new(
            "non-identifier head in absent constant application",
        ));
    };
    match qname.as_str() {
        "Stdlib.ZArith.BinInt.Z.add" if args.len() == 2 => {
            if let (ConstVal::Int(a), ConstVal::Int(b)) = (
                eval_term(spec, domains, args[0].term(), depth + 1)?,
                eval_term(spec, domains, args[1].term(), depth + 1)?,
            ) {
                return a.checked_add(b).map(ConstVal::Int).ok_or_else(|| {
                    RustGenError::new("integer overflow in absent constant `Z.add`")
                });
            }
        }
        "Stdlib.ZArith.BinInt.Z.sub" if args.len() == 2 => {
            if let (ConstVal::Int(a), ConstVal::Int(b)) = (
                eval_term(spec, domains, args[0].term(), depth + 1)?,
                eval_term(spec, domains, args[1].term(), depth + 1)?,
            ) {
                return a.checked_sub(b).map(ConstVal::Int).ok_or_else(|| {
                    RustGenError::new("integer overflow in absent constant `Z.sub`")
                });
            }
        }
        _ => {}
    }
    let Some(short) = qname.strip_prefix(PROOF_PREFIX) else {
        return Err(RustGenError::new(format!(
            "unsupported application `{qname}` in absent constant"
        )));
    };
    if let Some(&n) = domains.const_ints().get(short) {
        return Ok(ConstVal::Int(n));
    }
    if let Some(&b) = domains.const_bools().get(short) {
        return Ok(ConstVal::Bool(b));
    }
    for (rec_name, def) in spec.iter() {
        if let PrintedDef::Record(rec) = def {
            if rec.constructor() == short && args.len() == rec.fields().len() {
                let mut map = BTreeMap::new();
                for (f, a) in rec.fields().iter().zip(args) {
                    let v = eval_term(spec, domains, a.term(), depth + 1)?;
                    let _prev = map.insert(f.name().to_owned(), v);
                }
                return Ok(ConstVal::Record(rec_name.to_owned(), map));
            }
        }
    }
    if let Some(PrintedDef::Definition { body, .. }) = spec.get(short) {
        return eval_const_def_app(spec, domains, qname, body, args, depth);
    }
    Err(RustGenError::new(format!(
        "cannot evaluate `{qname}` in absent constant"
    )))
}

fn eval_const_def_app(
    spec: &PrintedSpec,
    domains: &CoreDomains,
    qname: &str,
    body: &AstTerm,
    args: &[crate::Arg],
    depth: usize,
) -> Result<ConstVal, RustGenError> {
    let mut inner = body;
    let mut expected_args = 0usize;
    while let AstTerm::Fun { binders, body: nxt } = inner {
        if binders
            .first()
            .is_some_and(|b| matches!(b.ty(), AstTerm::Ident(t) if t == "Proof.Spec.Constants"))
        {
            expected_args += binders.len();
            inner = nxt;
        } else {
            return Err(RustGenError::new(format!(
                "absent constant `{qname}` takes non-Constants arguments"
            )));
        }
    }
    if args.len() != expected_args {
        return Err(RustGenError::new(format!(
            "absent constant `{qname}` called with {} arguments, expected {expected_args}",
            args.len()
        )));
    }
    eval_term(spec, domains, inner, depth + 1)
}
