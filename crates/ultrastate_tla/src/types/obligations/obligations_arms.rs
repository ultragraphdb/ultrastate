// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use tla_tools_resolve::{Builtin, DefBody, DefId, Expr, ExprKind, Local};

use super::types_error;
use crate::utils::admission::Admission;
use crate::utils::arm_plan::ArmPlan;
use crate::utils::read_set::ReadSet;
use crate::utils::rewrite::candidates;
use crate::utils::value_domain::ValueDomain;
use crate::{Field, NodeTypes, ObligationError, StepArm, TlaModel, TlaType, UnionType};

/// `Step`, its arms and what the check of each varies.
pub(super) fn read_arms(
    model: &TlaModel,
    types: &NodeTypes,
    admission: &Admission,
) -> Result<(DefId, Vec<StepArm>, Vec<ArmPlan>), ObligationError> {
    let module = model.module();
    let shape = |what: &str| ObligationError::StepShape(what.to_owned());
    let step = module
        .definition("Step")
        .ok_or_else(|| shape("there is no definition Step"))?;
    let info = module.spec().def(step);
    let DefBody::Expr(body) = &info.body else {
        return Err(shape("Step is a function definition"));
    };
    if info.params.len() != 2 {
        return Err(shape("Step does not take two parameters"));
    }
    let ExprKind::Case { arms, other } = &body.kind else {
        return Err(shape("Step's body is not a CASE"));
    };
    let at = |expr: &Expr| module.location(info.module, expr.span.start);
    if let Some(other) = other {
        return Err(ObligationError::ArmWithoutTag {
            arm: arms.len() + 1,
            location: at(other),
        });
    }
    let mut tags = Vec::with_capacity(arms.len());
    for (position, (guard, _)) in arms.iter().enumerate() {
        let tag = arm_tag(guard).ok_or_else(|| ObligationError::ArmWithoutTag {
            arm: position + 1,
            location: at(guard),
        })?;
        tags.push(tag);
    }
    check_tags(&tags, types.event())?;
    let mut step_arms = Vec::with_capacity(arms.len());
    let mut plans = Vec::with_capacity(arms.len());
    for (index, ((guard, value), tag)) in arms.iter().zip(&tags).enumerate() {
        let spec = module.spec();
        let reads = ReadSet::of(spec, guard).union(ReadSet::of(spec, value));
        let support = reads.support(types.node().fields().iter().map(Field::name));
        let names = support
            .iter()
            .filter_map(|&field| types.node().fields().get(field))
            .map(|field| field.name().to_owned())
            .collect();
        let operators = operator_names(model, guard, value);
        let variant = types.event().variant(tag).cloned().into_iter().collect();
        let events = TlaType::Union(UnionType::new(None, variant));
        let events = ValueDomain::of(&events, admission).map_err(types_error)?;
        step_arms.push(StepArm::new(tag, at(guard), names, operators));
        plans.push(ArmPlan {
            index,
            support,
            events,
        });
    }
    Ok((step, step_arms, plans))
}

/// The operators an arm with `guard` and `value` calls with `s` alone, each once.
fn operator_names(model: &TlaModel, guard: &Expr, value: &Expr) -> Vec<String> {
    let module = model.module();
    let spec = module.spec();
    let mut operators: Vec<String> = Vec::new();
    for (def, _) in candidates(spec, guard)
        .into_iter()
        .chain(candidates(spec, value))
    {
        let name = module.definition_name(def).to_owned();
        if !operators.contains(&name) {
            operators.push(name);
        }
    }
    operators
}

/// Refuses repeated tags, tags outside `Event`, and tags of `Event` no arm tests.
fn check_tags(tags: &[String], event: &UnionType) -> Result<(), ObligationError> {
    let mut seen = HashSet::new();
    for tag in tags {
        if !seen.insert(tag.as_str()) {
            return Err(ObligationError::TagRepeated(tag.clone()));
        }
        if event.variant(tag).is_none() {
            return Err(ObligationError::TagOutsideEvent(tag.clone()));
        }
    }
    match event
        .variants()
        .iter()
        .find(|variant| !seen.contains(variant.tag()))
    {
        Some(missing) => Err(ObligationError::TagMissing(missing.tag().to_owned())),
        None => Ok(()),
    }
}

/// The tag `guard` tests: `guard` is `e.tag = "T"` or `"T" = e.tag`.
fn arm_tag(guard: &Expr) -> Option<String> {
    let ExprKind::Builtin {
        op: Builtin::Eq,
        args,
    } = &guard.kind
    else {
        return None;
    };
    let [left, right] = args.as_slice() else {
        return None;
    };
    match (&left.kind, &right.kind) {
        (_, ExprKind::Str(tag)) if is_e_tag(left) => Some(tag.as_str().to_owned()),
        (ExprKind::Str(tag), _) if is_e_tag(right) => Some(tag.as_str().to_owned()),
        _ => None,
    }
}

/// Whether `expr` is `e.tag`, `e` being `Step`'s second parameter.
fn is_e_tag(expr: &Expr) -> bool {
    let ExprKind::Dot { record, field } = &expr.kind else {
        return false;
    };
    field.as_str() == "tag" && matches!(record.kind, ExprKind::Local(Local { hops: 0, slot: 1 }))
}
