// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Quantified domain conjunct matchers (`In`, `Set`, `Fun`, `Set2D`) and field-prefix rewriting.

use std::collections::BTreeMap;

use super::conjunct_match::{as_in, as_set_mem_hyp, target_of, unfold_pred, TargetMode};
use super::conjunct_rewrite::rewrite_applied_field;
use super::conjuncts::{parse_predicate_fields, FieldAcc};
use super::eval::ConstEnv;
use super::FieldDomain;
use crate::{AstTerm, Binder, PrintedSpec, RustGenError};

pub(super) fn absorb_forall(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    owner: &str,
    mode: TargetMode<'_>,
    binders: &[Binder],
    body: &AstTerm,
    accs: &mut BTreeMap<String, FieldAcc>,
) -> Result<bool, RustGenError> {
    let Some((x_binder, hyp, concl)) = split_forall_pair(binders, body) else {
        return Ok(false);
    };
    let x = x_binder.name();
    let hyp_u = unfold_pred(spec, hyp.ty(), 0);
    if try_absorb_in_forall(spec, env, owner, mode, x, &hyp_u, &concl, accs)? {
        return Ok(true);
    }
    if try_absorb_set_forall(spec, env, owner, mode, x, &hyp_u, &concl, accs)? {
        return Ok(true);
    }
    try_absorb_fun_forall(spec, env, owner, mode, x, &hyp_u, &concl, accs)
}

fn split_forall_pair<'a>(
    binders: &'a [Binder],
    body: &'a AstTerm,
) -> Option<(&'a Binder, &'a Binder, AstTerm)> {
    match binders {
        [x_binder, hyp] => Some((x_binder, hyp, body.clone())),
        [x_binder, hyp, rest @ ..] => Some((
            x_binder,
            hyp,
            AstTerm::Forall {
                binders: rest.to_vec(),
                body: Box::new(body.clone()),
            },
        )),
        [x_binder] => {
            let AstTerm::Forall {
                binders: hyp_binders,
                body: concl,
            } = body
            else {
                return None;
            };
            match hyp_binders.as_slice() {
                [hyp] => Some((x_binder, hyp, concl.as_ref().clone())),
                [hyp, rest @ ..] => Some((
                    x_binder,
                    hyp,
                    AstTerm::Forall {
                        binders: rest.to_vec(),
                        body: concl.clone(),
                    },
                )),
                [] => None,
            }
        }
        [] => None,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "forall helper threads spec, constants, target mode, quantifier variable, hypothesis, conclusion, and accumulator"
)]
fn try_absorb_in_forall(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    owner: &str,
    mode: TargetMode<'_>,
    x: &str,
    hyp_u: &AstTerm,
    concl: &AstTerm,
    accs: &mut BTreeMap<String, FieldAcc>,
) -> Result<bool, RustGenError> {
    let Some((_x_t, f_t)) = as_in(hyp_u, x) else {
        return Ok(false);
    };
    let Some(target) = target_of(f_t, mode) else {
        return Ok(false);
    };
    let x_slice = [x.to_owned()];
    let empty_hints = BTreeMap::new();
    let elem_map = parse_predicate_fields(
        spec,
        env,
        owner,
        TargetMode::Binders(&x_slice),
        concl,
        &empty_hints,
    )?;
    let elem = elem_map
        .get(x)
        .cloned()
        .ok_or_else(|| RustGenError::at(owner, format!("missing element domain for `{target}`")))?;
    accs.entry(target).or_default().set_elem(elem);
    Ok(true)
}

#[expect(
    clippy::too_many_arguments,
    reason = "forall helper threads spec, constants, target mode, quantifier variable, hypothesis, conclusion, and accumulator"
)]
fn try_absorb_set_forall(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    owner: &str,
    mode: TargetMode<'_>,
    x: &str,
    hyp_u: &AstTerm,
    concl: &AstTerm,
    accs: &mut BTreeMap<String, FieldAcc>,
) -> Result<bool, RustGenError> {
    let Some(target) = as_set_mem_hyp(hyp_u, x, mode) else {
        return Ok(false);
    };
    let x_slice = [x.to_owned()];
    let empty_hints = BTreeMap::new();
    let range_map = parse_predicate_fields(
        spec,
        env,
        owner,
        TargetMode::Binders(&x_slice),
        concl,
        &empty_hints,
    )?;
    let Some(FieldDomain::IntRange {
        lo,
        hi,
        extra: None,
    }) = range_map.get(x)
    else {
        return Err(RustGenError::at(
            owner,
            format!("set `{target}` must have a range domain"),
        ));
    };
    accs.entry(target)
        .or_default()
        .set_direct(FieldDomain::Set { lo: *lo, hi: *hi });
    Ok(true)
}

#[expect(
    clippy::too_many_arguments,
    reason = "forall helper threads spec, constants, target mode, quantifier variable, hypothesis, conclusion, and accumulator"
)]
fn try_absorb_fun_forall(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    owner: &str,
    mode: TargetMode<'_>,
    x: &str,
    hyp_u: &AstTerm,
    concl: &AstTerm,
    accs: &mut BTreeMap<String, FieldAcc>,
) -> Result<bool, RustGenError> {
    let x_slice = [x.to_owned()];
    let empty_hints = BTreeMap::new();
    let idx_dom = match parse_predicate_fields(
        spec,
        env,
        owner,
        TargetMode::Binders(&x_slice),
        hyp_u,
        &empty_hints,
    ) {
        Ok(map) => map,
        Err(err) if is_fatal_domain_error(&err) => return Err(err),
        Err(_) => return Ok(false),
    };
    let Some(FieldDomain::IntRange {
        lo,
        hi,
        extra: None,
    }) = idx_dom.get(x)
    else {
        return Ok(false);
    };
    if try_absorb_nested_set2d(spec, env, owner, mode, x, *lo, *hi, concl, accs)? {
        return Ok(true);
    }
    if let Some((target, val_dom)) = parse_fun_codomain(spec, env, owner, mode, x, concl)? {
        let dom = match val_dom {
            FieldDomain::Set {
                lo: inner_lo,
                hi: inner_hi,
            } => FieldDomain::Set2D {
                outer_lo: *lo,
                outer_hi: *hi,
                inner_lo,
                inner_hi,
            },
            other @ (FieldDomain::IntRange { .. }
            | FieldDomain::Bool
            | FieldDomain::Enum(_)
            | FieldDomain::Record(_)
            | FieldDomain::Inductive(_)
            | FieldDomain::Fun { .. }
            | FieldDomain::Set2D { .. }
            | FieldDomain::Seq { .. }
            | FieldDomain::Table { .. }
            | FieldDomain::OptRecord { .. }) => FieldDomain::Fun {
                lo: *lo,
                hi: *hi,
                value: Box::new(other),
            },
        };
        accs.entry(target).or_default().set_direct(dom);
        return Ok(true);
    }
    Ok(false)
}

#[expect(
    clippy::too_many_arguments,
    reason = "nested Set2D matcher threads spec, constants, target mode, outer bounds, conclusion, and accumulator"
)]
fn try_absorb_nested_set2d(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    owner: &str,
    mode: TargetMode<'_>,
    x: &str,
    lo: i64,
    hi: i64,
    concl: &AstTerm,
    accs: &mut BTreeMap<String, FieldAcc>,
) -> Result<bool, RustGenError> {
    let AstTerm::Forall {
        binders: inner_binders,
        body: inner_body,
    } = concl
    else {
        return Ok(false);
    };
    let Some((y_b, d1, inner_concl)) = split_forall_pair(inner_binders, inner_body) else {
        return Ok(false);
    };
    if !matches!(&inner_concl, AstTerm::Forall { .. }) {
        return Ok(false);
    }
    let y_slice = [y_b.name().to_owned()];
    let empty_hints = BTreeMap::new();
    let d1_map = parse_predicate_fields(
        spec,
        env,
        owner,
        TargetMode::Binders(&y_slice),
        d1.ty(),
        &empty_hints,
    )?;
    let Some(FieldDomain::IntRange {
        lo: d1_lo,
        hi: d1_hi,
        extra: None,
    }) = d1_map.get(y_b.name())
    else {
        return Ok(false);
    };
    let rebuilt = AstTerm::Forall {
        binders: vec![y_b.clone()],
        body: Box::new(inner_concl),
    };
    if let Some((target, FieldDomain::Set { lo: il, hi: ih })) =
        parse_fun_codomain(spec, env, owner, mode, x, &rebuilt)?
    {
        if *d1_lo > il || *d1_hi < ih {
            return Err(RustGenError::at(
                owner,
                format!(
                    "Set2D inner hypothesis {d1_lo}..={d1_hi} does not cover {il}..={ih} on `{target}`"
                ),
            ));
        }
        accs.entry(target)
            .or_default()
            .set_direct(FieldDomain::Set2D {
                outer_lo: lo,
                outer_hi: hi,
                inner_lo: il,
                inner_hi: ih,
            });
        return Ok(true);
    }
    Ok(false)
}

fn is_fatal_domain_error(err: &RustGenError) -> bool {
    let msg = err.to_string();
    msg.contains("past i32") || msg.contains("overflow") || msg.contains("two domains")
}

fn parse_fun_codomain(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    owner: &str,
    mode: TargetMode<'_>,
    idx_var: &str,
    concl: &AstTerm,
) -> Result<Option<(String, FieldDomain)>, RustGenError> {
    let mut target_found: Option<String> = None;
    let rewritten = rewrite_applied_field(owner, concl, mode, idx_var, &mut target_found)?;
    let Some(target) = target_found else {
        return Ok(None);
    };
    let val_slice = ["__val".to_owned()];
    let empty_hints = BTreeMap::new();
    let parsed = parse_predicate_fields(
        spec,
        env,
        owner,
        TargetMode::Binders(&val_slice),
        &rewritten,
        &empty_hints,
    )?;
    Ok(parsed.get("__val").cloned().map(|dom| (target, dom)))
}
