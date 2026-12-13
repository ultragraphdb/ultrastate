// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use tla_tools_resolve::{Builtin, DefBody, DefId, Expr, ExprKind, Local, Spec};

use super::types_error;
use crate::types::admission::Admission;
use crate::types::arm_plan::ArmPlan;
use crate::types::read_set::ReadSet;
use crate::types::value_domain::ValueDomain;
use crate::utils::rewrite::candidates;
use crate::{
    Field, Location, NodeTypes, ObligationError, RecordType, StepArm, TlaModel, TlaType, UnionType,
};

/// `Step`, its arms and what the check of each varies.
pub(super) fn read_arms(
    model: &TlaModel,
    types: &NodeTypes,
    admission: &Admission,
) -> Result<(DefId, Vec<StepArm>, Vec<ArmPlan>), ObligationError> {
    let (step, arms) = step_arms(model)?;
    let module = model.module();
    let info = module.spec().def(step);
    let at = |expr: &Expr| module.location(info.module, expr.span.start);
    let mut tags = Vec::with_capacity(arms.len());
    for (position, (guard, _)) in arms.iter().enumerate() {
        let tag = arm_tag(guard).ok_or_else(|| ObligationError::ArmWithoutTag {
            arm: position + 1,
            location: at(guard),
        })?;
        tags.push((tag, at(guard)));
    }
    check_tags(&tags, types.event())?;
    let node = types.node();
    let mut step_arms = Vec::with_capacity(arms.len());
    let mut plans = Vec::with_capacity(arms.len());
    for ((guard, value), (tag, location)) in arms.iter().zip(tags) {
        let spec = module.spec();
        let reads =
            ReadSet::of(spec, model, node, guard).union(ReadSet::of(spec, model, node, value));
        let support = reads.support(node.fields().iter().map(Field::name));
        let names = support
            .iter()
            .filter_map(|&field| node.fields().get(field))
            .map(|field| field.name().to_owned())
            .collect();
        let operators = arm_calls(spec, model, node, guard, value)
            .into_iter()
            .map(|(def, _)| module.definition_name(def).to_owned())
            .collect();
        let variant = types.event().variant(&tag).cloned().into_iter().collect();
        let events = TlaType::Union(UnionType::new(None, variant));
        let events = ValueDomain::of(&events, admission).map_err(types_error)?;
        step_arms.push(StepArm::new(&tag, location, names, operators));
        plans.push(ArmPlan { support, events });
    }
    Ok((step, step_arms, plans))
}

/// The guards and values of the arms of a `CASE`.
type CaseArms<'m> = &'m [(Expr, Expr)];

/// `Step` and the arms of its `CASE`.
fn step_arms(model: &TlaModel) -> Result<(DefId, CaseArms<'_>), ObligationError> {
    let module = model.module();
    let Some(step) = module.definition("Step") else {
        return Err(ObligationError::StepShape {
            what: "there is no definition Step".to_owned(),
            location: None,
        });
    };
    let shape = |what: &str| ObligationError::StepShape {
        what: what.to_owned(),
        location: Some(module.definition_location(step)),
    };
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
    if let Some(other) = other {
        return Err(ObligationError::ArmWithoutTag {
            arm: arms.len() + 1,
            location: module.location(info.module, other.span.start),
        });
    }
    Ok((step, arms))
}

/// The calls of operators an arm with `guard` and `value` abstracts, one per operator, in the
/// order first written.
pub(super) fn arm_calls<'e>(
    spec: &Spec,
    model: &TlaModel,
    node: &RecordType,
    guard: &'e Expr,
    value: &'e Expr,
) -> Vec<(DefId, &'e Expr)> {
    let mut calls: Vec<(DefId, &'e Expr)> = Vec::new();
    let found = candidates(spec, model, node, guard)
        .into_iter()
        .chain(candidates(spec, model, node, value));
    for (def, call) in found {
        if !calls.iter().any(|(known, _)| *known == def) {
            calls.push((def, call));
        }
    }
    calls
}

/// Refuses repeated tags, tags outside `Event`, and tags of `Event` no arm tests; each arm's
/// tag is listed with where its guard stands.
fn check_tags(tags: &[(String, Location)], event: &UnionType) -> Result<(), ObligationError> {
    let mut seen = HashSet::new();
    for (tag, location) in tags {
        if !seen.insert(tag.as_str()) {
            let (tag, location) = (tag.clone(), location.clone());
            return Err(ObligationError::TagRepeated { tag, location });
        }
        if event.variant(tag).is_none() {
            let (tag, location) = (tag.clone(), location.clone());
            return Err(ObligationError::TagOutsideEvent { tag, location });
        }
    }
    match event
        .variants()
        .iter()
        .find(|variant| !seen.contains(variant.tag()))
    {
        Some(missing) => Err(ObligationError::TagMissing {
            tag: missing.tag().to_owned(),
            location: missing.location().clone(),
        }),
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
