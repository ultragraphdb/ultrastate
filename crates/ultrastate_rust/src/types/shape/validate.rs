// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Validates the required `Spec.v` declarations and extracts [`CoreShape`].

use std::collections::BTreeMap;

use super::of_message::parse_of_message;
use super::refusals::check_all_defs;
use super::CoreShape;
use crate::{
    AstTerm, Binder, PrintedDef, PrintedInductive, PrintedRecord, PrintedSpec, RustGenError,
};

const Z_TYPE: &str = "Corelib.Numbers.BinNums.Z";
const BOOL_TYPE: &str = "Corelib.Init.Datatypes.bool";
const LIST_TYPE: &str = "Corelib.Init.Datatypes.list";
pub(super) const PROOF_PREFIX: &str = "Proof.Spec.";

type EventShape = (bool, Option<PrintedInductive>, BTreeMap<String, String>);

pub(super) fn validate_shape(spec: &PrintedSpec) -> Result<CoreShape, RustGenError> {
    check_all_defs(spec)?;
    let constants = require_record(spec, "Constants")?;
    validate_constants(&constants)?;
    let node = require_record(spec, "Node")?;
    let event = require_inductive(spec, "Event")?;
    let node_out = require_record(spec, "NodeOut")?;
    let node_out_ctor = node_out.constructor().to_owned();
    let out_elem_type = validate_node_out(&node_out, spec)?;
    require_def(spec, "NodeOK")?;
    if out_elem_type != "Node" {
        require_def(spec, &format!("{out_elem_type}OK"))?;
    }
    let (is_cluster, message, event_map) = validate_event_shape(spec, &event)?;
    let (init_param, init_body) = validate_init_node(spec)?;
    let (uses_constants_param, step_node_param, step_event_param, step_body) = validate_step(spec)?;
    require_def(spec, "Assumptions")?;
    Ok(CoreShape {
        constants,
        node,
        event,
        message,
        node_out_ctor,
        out_elem_type,
        is_cluster,
        event_map,
        init_param,
        init_body,
        step_node_param,
        step_event_param,
        step_body,
        uses_constants_param,
    })
}

fn require_record(spec: &PrintedSpec, name: &str) -> Result<PrintedRecord, RustGenError> {
    match spec.get(name) {
        Some(PrintedDef::Record(record)) => Ok(record.clone()),
        Some(_) | None => Err(RustGenError::at(
            name,
            format!("the specification defines no record `{name}`"),
        )),
    }
}

fn require_inductive(spec: &PrintedSpec, name: &str) -> Result<PrintedInductive, RustGenError> {
    match spec.get(name) {
        Some(PrintedDef::Inductive(ind)) => Ok(ind.clone()),
        Some(_) | None => Err(RustGenError::at(
            name,
            format!("the specification defines no inductive `{name}`"),
        )),
    }
}

fn require_def(spec: &PrintedSpec, name: &str) -> Result<(), RustGenError> {
    if matches!(spec.get(name), Some(PrintedDef::Definition { .. })) {
        Ok(())
    } else {
        Err(RustGenError::at(
            name,
            format!("the specification defines no `{name}`"),
        ))
    }
}

fn validate_constants(constants: &PrintedRecord) -> Result<(), RustGenError> {
    for field in constants.fields() {
        let ok = matches!(field.ty(), AstTerm::Ident(name) if name == Z_TYPE || name == BOOL_TYPE);
        if !ok {
            return Err(RustGenError::at(
                "Constants",
                format!("the field `{}` must be of `Z` or `bool`", field.name()),
            ));
        }
    }
    Ok(())
}

fn validate_node_out(node_out: &PrintedRecord, spec: &PrintedSpec) -> Result<String, RustGenError> {
    let mut node_ok = false;
    let mut out_elem: Option<String> = None;
    for field in node_out.fields() {
        match field.name() {
            "node" => {
                if !is_proof_ident(field.ty(), "Node") {
                    return Err(RustGenError::at(
                        "NodeOut",
                        "the field `node` must have type `Node`",
                    ));
                }
                node_ok = true;
            }
            "out" => {
                out_elem = Some(extract_list_elem(field.ty(), spec)?);
            }
            extra => {
                return Err(RustGenError::at(
                    "NodeOut",
                    format!("the field `{extra}` is one too many"),
                ));
            }
        }
    }
    if !node_ok {
        return Err(RustGenError::at(
            "NodeOut",
            "the record `NodeOut` defines no field `node`",
        ));
    }
    out_elem
        .ok_or_else(|| RustGenError::at("NodeOut", "the record `NodeOut` defines no field `out`"))
}

fn extract_list_elem(ty: &AstTerm, spec: &PrintedSpec) -> Result<String, RustGenError> {
    let AstTerm::App { head, args, .. } = ty else {
        return Err(RustGenError::at(
            "NodeOut",
            "the field `out` must have type `list T`",
        ));
    };
    let (AstTerm::Ident(list_name), [elem_arg]) = (head.as_ref(), args.as_slice()) else {
        return Err(RustGenError::at(
            "NodeOut",
            "the field `out` must have type `list T`",
        ));
    };
    if list_name != LIST_TYPE {
        return Err(RustGenError::at(
            "NodeOut",
            "the field `out` must have type `list T`",
        ));
    }
    let AstTerm::Ident(elem_qname) = elem_arg.term() else {
        return Err(RustGenError::at(
            "NodeOut",
            "the element type of `out` must be a record or an inductive",
        ));
    };
    let short = elem_qname
        .strip_prefix(PROOF_PREFIX)
        .unwrap_or(elem_qname.as_str());
    if !matches!(
        spec.get(short),
        Some(PrintedDef::Record(_) | PrintedDef::Inductive(_))
    ) {
        return Err(RustGenError::at(
            "NodeOut",
            format!("the element type `{short}` of `out` must be a record or an inductive"),
        ));
    }
    Ok(short.to_owned())
}

fn validate_event_shape(
    spec: &PrintedSpec,
    event: &PrintedInductive,
) -> Result<EventShape, RustGenError> {
    if spec.get("EventOK").is_some() {
        return Ok((false, None, BTreeMap::new()));
    }
    if spec.get("LocalEventOK").is_none() || spec.get("MessageOK").is_none() {
        return Err(RustGenError::at(
            "EventOK",
            "the specification defines neither `EventOK` nor `LocalEventOK` with `MessageOK`",
        ));
    }
    let message = require_inductive(spec, "Message")?;
    let Some(PrintedDef::Definition { body, ty, .. }) = spec.get("of_message") else {
        return Err(RustGenError::at(
            "of_message",
            "a cluster specification must define `of_message : Message -> Event`",
        ));
    };
    let event_map = parse_of_message(body, ty, &message, event)?;
    Ok((true, Some(message), event_map))
}

fn validate_init_node(spec: &PrintedSpec) -> Result<(Option<Binder>, AstTerm), RustGenError> {
    let Some(PrintedDef::Definition { body, .. }) = spec.get("InitNode") else {
        return Err(RustGenError::at(
            "InitNode",
            "the specification defines no `InitNode`",
        ));
    };
    let (mut leading_lets, unwrapped) = peel_lets(body);
    let (mut binders, inner) = peel_fun(unwrapped);
    if binders
        .first()
        .is_some_and(|b| is_proof_ident(b.ty(), "Constants"))
    {
        let _c = binders.remove(0);
    }
    let (more_lets, inner) = peel_lets(inner);
    leading_lets.extend(more_lets);
    let (more_binders, final_inner) = peel_fun(inner);
    binders.extend(more_binders);
    let init_body = wrap_lets(leading_lets, final_inner.clone());
    match binders.as_slice() {
        [] => Ok((None, init_body)),
        [param] => {
            if !matches!(param.ty(), AstTerm::Ident(t) if t == Z_TYPE) {
                return Err(RustGenError::at(
                    "InitNode",
                    "the parameter of `InitNode` must have type `Z`",
                ));
            }
            Ok((Some(param.clone()), init_body))
        }
        [_, extra, ..] => Err(RustGenError::at(
            "InitNode",
            format!("the parameter `{}` is one too many", extra.name()),
        )),
    }
}

fn validate_step(spec: &PrintedSpec) -> Result<(bool, String, String, AstTerm), RustGenError> {
    let Some(PrintedDef::Definition { body, .. }) = spec.get("Step") else {
        return Err(RustGenError::at(
            "Step",
            "the specification defines no `Step`",
        ));
    };
    // Section `Let` can print before or after `{C : Constants}`.
    let (mut leading_lets, unwrapped) = peel_lets(body);
    let (mut binders, inner) = peel_fun(unwrapped);
    let uses_constants = binders
        .first()
        .is_some_and(|b| is_proof_ident(b.ty(), "Constants"));
    if uses_constants {
        let _c = binders.remove(0);
    }
    let (more_lets, inner) = peel_lets(inner);
    leading_lets.extend(more_lets);
    let (more_binders, final_inner) = peel_fun(inner);
    binders.extend(more_binders);
    if binders.len() > 2 {
        return Err(RustGenError::at(
            "Step",
            format!(
                "the parameter `{}` is one too many",
                extra_step_param(&binders)
            ),
        ));
    }
    if binders.len() < 2 {
        return Err(RustGenError::at(
            "Step",
            "`Step` must take a `Node` and an `Event`",
        ));
    }
    if !is_proof_ident(binders[0].ty(), "Node") {
        return Err(RustGenError::at(
            "Step",
            format!("the parameter `{}` is one too many", binders[0].name()),
        ));
    }
    if !is_proof_ident(binders[1].ty(), "Event") {
        return Err(RustGenError::at(
            "Step",
            format!("the parameter `{}` is one too many", binders[1].name()),
        ));
    }
    Ok((
        uses_constants,
        binders[0].name().to_owned(),
        binders[1].name().to_owned(),
        wrap_lets(leading_lets, final_inner.clone()),
    ))
}

type LetBinding = (String, Option<Box<AstTerm>>, Box<AstTerm>);

fn peel_lets(mut term: &AstTerm) -> (Vec<LetBinding>, &AstTerm) {
    let mut lets = Vec::new();
    while let AstTerm::Let {
        name,
        ty,
        value,
        body,
    } = term
    {
        lets.push((name.clone(), ty.clone(), value.clone()));
        term = body;
    }
    (lets, term)
}

fn wrap_lets(lets: Vec<LetBinding>, mut body: AstTerm) -> AstTerm {
    for (name, ty, value) in lets.into_iter().rev() {
        body = AstTerm::Let {
            name,
            ty,
            value,
            body: Box::new(body),
        };
    }
    body
}

fn extra_step_param(binders: &[Binder]) -> &str {
    let n = binders.len();
    if is_proof_ident(binders[n - 2].ty(), "Node") && is_proof_ident(binders[n - 1].ty(), "Event") {
        binders[0].name()
    } else if is_proof_ident(binders[0].ty(), "Node") && is_proof_ident(binders[1].ty(), "Event") {
        binders[2].name()
    } else {
        binders
            .iter()
            .find(|b| !is_proof_ident(b.ty(), "Node") && !is_proof_ident(b.ty(), "Event"))
            .unwrap_or(&binders[0])
            .name()
    }
}

pub(super) fn peel_fun(mut term: &AstTerm) -> (Vec<Binder>, &AstTerm) {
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

pub(super) fn is_proof_ident(term: &AstTerm, short: &str) -> bool {
    matches!(term, AstTerm::Ident(name) if name == &format!("{PROOF_PREFIX}{short}"))
}
