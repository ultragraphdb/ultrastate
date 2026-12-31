// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Upper-bound inference on `NodeOut.out` length by unfolding helpers (`Quiet`, `Send`, `SVCs`).

use std::collections::BTreeMap;

use super::eval::ConstEnv;
use crate::{AstTerm, CoreShape, PrintedDef, PrintedSpec, RustGenError};

const PROOF_PREFIX: &str = "Proof.Spec.";
const LIST_NIL: &str = "Corelib.Init.Datatypes.nil";
const LIST_CONS: &str = "Corelib.Init.Datatypes.cons";
const LIST_APP: &str = "Corelib.Init.Datatypes.app";
const LIST_MAP: &str = "Corelib.Lists.ListDef.map";
const ZR: &str = "UltraState.Ranges.zr";
const MEMBERS: &str = "UltraState.Majority.members";

pub(super) fn infer_max_out_len(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    shape: &CoreShape,
) -> Result<usize, RustGenError> {
    let lets = BTreeMap::new();
    out_len_of_node_out(
        spec,
        env,
        shape.node_out_ctor(),
        shape.step_body(),
        &lets,
        0,
    )
}

fn out_len_of_node_out(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    out_ctor: &str,
    term: &AstTerm,
    lets: &BTreeMap<String, usize>,
    depth: usize,
) -> Result<usize, RustGenError> {
    if depth >= 16 {
        return Err(RustGenError::at(
            "Step",
            "recursion depth exceeded sizing `out`",
        ));
    }
    match term {
        AstTerm::Match { branches, .. } => {
            let mut max_len = 0usize;
            for branch in branches {
                max_len = max_len.max(out_len_of_node_out(
                    spec,
                    env,
                    out_ctor,
                    branch.body(),
                    lets,
                    depth + 1,
                )?);
            }
            Ok(max_len)
        }
        AstTerm::Let {
            name, value, body, ..
        } => {
            let mut next = lets.clone();
            if let Ok(len) = list_len(spec, env, value, lets, depth + 1) {
                let _prev = next.insert(name.clone(), len);
            }
            out_len_of_node_out(spec, env, out_ctor, body, &next, depth + 1)
        }
        AstTerm::App { head, args, .. } => {
            out_len_of_app(spec, env, out_ctor, head, args, lets, depth)
        }
        AstTerm::Ident(name) => {
            if let Some(short) = name.strip_prefix(PROOF_PREFIX) {
                if let Some(PrintedDef::Definition { body, .. }) = spec.get(short) {
                    let (_, inner) = peel_fun_binders(body);
                    return out_len_of_node_out(spec, env, out_ctor, inner, lets, depth + 1);
                }
            }
            Err(RustGenError::at(
                "Step",
                format!("cannot infer `out` length for `{name}`"),
            ))
        }
        AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => Err(RustGenError::at("Step", "cannot infer `out` length")),
    }
}

fn out_len_of_app(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    out_ctor: &str,
    head: &AstTerm,
    args: &[crate::Arg],
    lets: &BTreeMap<String, usize>,
    depth: usize,
) -> Result<usize, RustGenError> {
    let AstTerm::Ident(qname) = head else {
        return Err(RustGenError::at("Step", "cannot size `out` expression"));
    };
    let Some(short) = qname.strip_prefix(PROOF_PREFIX) else {
        return Err(RustGenError::at(
            "Step",
            format!("cannot infer `out` length for `{qname}`"),
        ));
    };
    if short == out_ctor {
        let out_arg = args
            .last()
            .ok_or_else(|| RustGenError::at("Step", "malformed `NodeOut` constructor"))?;
        return list_len(spec, env, out_arg.term(), lets, depth + 1);
    }
    let Some(PrintedDef::Definition { body, .. }) = spec.get(short) else {
        return Err(RustGenError::at(
            "Step",
            format!("cannot infer `out` length for `{qname}`"),
        ));
    };
    let (binders, inner) = peel_fun_binders(body);
    let mut next = BTreeMap::new();
    for (b, a) in binders.iter().zip(args) {
        if let Ok(len) = list_len(spec, env, a.term(), lets, depth + 1) {
            let _prev = next.insert(b.name().to_owned(), len);
        }
    }
    out_len_of_node_out(spec, env, out_ctor, inner, &next, depth + 1)
}

fn list_len(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    term: &AstTerm,
    lets: &BTreeMap<String, usize>,
    depth: usize,
) -> Result<usize, RustGenError> {
    if depth >= 16 {
        return Err(RustGenError::at(
            "Step",
            "recursion depth exceeded sizing `out` list",
        ));
    }
    match term {
        AstTerm::Ident(name) if name == LIST_NIL => Ok(0),
        AstTerm::Ident(name) => lets.get(name).copied().ok_or_else(|| {
            RustGenError::at(
                "Step",
                format!("cannot infer `out` list length for `{name}`"),
            )
        }),
        AstTerm::App { head, args, .. } => list_app_len(spec, env, head, args, lets, depth),
        AstTerm::Match { branches, .. } => {
            let mut max_len = 0usize;
            for branch in branches {
                max_len = max_len.max(list_len(spec, env, branch.body(), lets, depth + 1)?);
            }
            Ok(max_len)
        }
        AstTerm::Let {
            name, value, body, ..
        } => {
            let mut next = lets.clone();
            if let Ok(len) = list_len(spec, env, value, lets, depth + 1) {
                let _prev = next.insert(name.clone(), len);
            }
            list_len(spec, env, body, &next, depth + 1)
        }
        AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => Err(RustGenError::at("Step", "cannot size non-list `out` value")),
    }
}

fn list_app_len(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    head: &AstTerm,
    args: &[crate::Arg],
    lets: &BTreeMap<String, usize>,
    depth: usize,
) -> Result<usize, RustGenError> {
    let AstTerm::Ident(qname) = head else {
        return Err(RustGenError::at(
            "Step",
            "cannot size non-identifier `out` list",
        ));
    };
    match qname.as_str() {
        LIST_NIL => Ok(0),
        LIST_CONS => {
            let tail = args
                .last()
                .ok_or_else(|| RustGenError::at("Step", "malformed `cons`"))?;
            let rest = list_len(spec, env, tail.term(), lets, depth + 1)?;
            rest.checked_add(1)
                .ok_or_else(|| RustGenError::at("Step", "`out` length overflow"))
        }
        LIST_APP => {
            let n = args.len();
            if n < 2 {
                return Err(RustGenError::at("Step", "malformed `app`"));
            }
            let l = list_len(spec, env, args[n - 2].term(), lets, depth + 1)?;
            let r = list_len(spec, env, args[n - 1].term(), lets, depth + 1)?;
            l.checked_add(r)
                .ok_or_else(|| RustGenError::at("Step", "`out` length overflow"))
        }
        LIST_MAP => {
            let src = args
                .last()
                .ok_or_else(|| RustGenError::at("Step", "malformed `map`"))?;
            list_len(spec, env, src.term(), lets, depth + 1)
        }
        ZR => eval_range_len(env, args),
        MEMBERS => {
            let [n_t] = args else {
                return Err(RustGenError::at("Step", "malformed `members`"));
            };
            let n = env.eval_int("Step", n_t.term())?;
            usize::try_from(n.max(0))
                .map_err(|_| RustGenError::at("Step", "`members` bound overflows usize"))
        }
        _ => {
            if let Some(short) = qname.strip_prefix(PROOF_PREFIX) {
                if let Some(PrintedDef::Definition { body, .. }) = spec.get(short) {
                    let (binders, inner) = peel_fun_binders(body);
                    let mut next = BTreeMap::new();
                    for (b, a) in binders.iter().zip(args) {
                        if let Ok(len) = list_len(spec, env, a.term(), lets, depth + 1) {
                            let _prev = next.insert(b.name().to_owned(), len);
                        }
                    }
                    return list_len(spec, env, inner, &next, depth + 1);
                }
            }
            Err(RustGenError::at(
                "Step",
                format!("cannot infer `out` list length for `{qname}`"),
            ))
        }
    }
}

fn eval_range_len(env: &ConstEnv<'_>, args: &[crate::Arg]) -> Result<usize, RustGenError> {
    let [lo_t, hi_t] = args else {
        return Err(RustGenError::at("Step", "malformed `zr`"));
    };
    let lo = env.eval_int("Step", lo_t.term())?;
    let hi = env.eval_int("Step", hi_t.term())?;
    let span = hi
        .checked_sub(lo)
        .and_then(|d| d.checked_add(1))
        .ok_or_else(|| RustGenError::at("Step", "`zr` range overflows i64"))?;
    usize::try_from(span.max(0)).map_err(|_| RustGenError::at("Step", "`zr` range overflows usize"))
}

fn peel_fun_binders(mut term: &AstTerm) -> (Vec<crate::Binder>, &AstTerm) {
    let mut binders = Vec::new();
    while let AstTerm::Fun {
        binders: group,
        body,
    } = term
    {
        binders.extend(group.iter().cloned());
        term = body;
    }
    (binders, term)
}
