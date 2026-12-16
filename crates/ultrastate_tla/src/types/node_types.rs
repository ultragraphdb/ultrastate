// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils::step_capacity;
use crate::utils::typer::Typer;
use crate::{IntDomain, RecordType, Refusal, SubsetError, TlaModel, TlaType, UnionType};

/// The types of a node specification: the record `Node`, the unions `Event` and `Message`, the
/// step's result type `NodeOut` as the specification writes it, if it defines it, and every
/// named integer domain they use, each with its bounds and its sentinel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeTypes {
    node: RecordType,
    event: UnionType,
    message: UnionType,
    step_result: Option<RecordType>,
    capacity: usize,
    capacity_written: bool,
    domains: Vec<IntDomain>,
}

impl NodeTypes {
    /// The types `model` defines.
    ///
    /// # Errors
    /// A [`SubsetError`] when a definition is missing, or `Node` is not a set of records, or
    /// `Event` or `Message` not a union of tagged record sets, or `NodeOut`, where defined, not
    /// `[node : Node, out : BSeq(Message, n)]`, or a domain has no type.
    pub fn read(model: &TlaModel) -> Result<Self, SubsetError> {
        let mut typer = Typer::new(model);
        let TlaType::Record(node) = typer.named("Node")? else {
            return Err(not_a("Node", "set of records", model));
        };
        let TlaType::Union(event) = typer.named("Event")? else {
            return Err(not_a("Event", "union of tagged record sets", model));
        };
        let TlaType::Union(message) = typer.named("Message")? else {
            return Err(not_a("Message", "union of tagged record sets", model));
        };
        let (step_result, capacity) = match model.module().definition(STEP_RESULT) {
            Some(_) => step_result(&mut typer, &node, &message, model)?,
            None => (None, 1),
        };
        Ok(Self {
            node,
            event,
            message,
            step_result,
            capacity,
            capacity_written: step_capacity::is_written(model, STEP_RESULT),
            domains: typer.into_domains(),
        })
    }

    /// The record type `Node`.
    #[must_use]
    pub fn node(&self) -> &RecordType {
        &self.node
    }

    /// The union `Event`.
    #[must_use]
    pub fn event(&self) -> &UnionType {
        &self.event
    }

    /// The union `Message`.
    #[must_use]
    pub fn message(&self) -> &UnionType {
        &self.message
    }

    /// The step's result type, `NodeOut == [node : Node, out : BSeq(Message, n)]`, if the
    /// specification defines it.
    #[must_use]
    pub fn step_result(&self) -> Option<&RecordType> {
        self.step_result.as_ref()
    }

    /// The outbox's capacity: the `n` of `NodeOut`'s `BSeq(Message, n)` in the specification,
    /// and one without `NodeOut`.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Whether the specification's text alone gives the outbox's capacity and the constants it
    /// reads: no definition from `NodeOut`'s body to the `n` of its `BSeq(Message, n)`, nor one
    /// `n` reads, is replaced by the configuration.
    #[must_use]
    pub fn capacity_is_written(&self) -> bool {
        self.capacity_written
    }

    /// The named integer domains, in the order the types use them.
    #[must_use]
    pub fn domains(&self) -> &[IntDomain] {
        &self.domains
    }

    /// The named integer domain `name`.
    #[must_use]
    pub fn domain(&self, name: &str) -> Option<&IntDomain> {
        self.domains
            .iter()
            .find(|domain| domain.name() == Some(name))
    }
}

/// The definition of the step's result type.
const STEP_RESULT: &str = "NodeOut";

/// The step's result type and the outbox's capacity, as the specification writes `NodeOut`,
/// whatever the configuration replaces it with; refused unless the type is
/// `[node : Node, out : BSeq(Message, n)]` for the types `node` and `message`.
fn step_result(
    typer: &mut Typer<'_>,
    node: &RecordType,
    message: &UnionType,
    model: &TlaModel,
) -> Result<(Option<RecordType>, usize), SubsetError> {
    let shape = "[node : Node, out : BSeq(Message, n)]";
    let TlaType::Record(result) = typer.written(STEP_RESULT)? else {
        return Err(not_a(STEP_RESULT, shape, model));
    };
    let node_field = result.field("node").map(crate::Field::ty);
    let out_field = result.field("out").map(crate::Field::ty);
    let capacity = match (node_field, out_field) {
        (Some(TlaType::Record(n)), Some(TlaType::Seq(out)))
            if n == node
                && result.fields().len() == 2
                && result.sentinel().is_none()
                && matches!(out.element(), TlaType::Union(m) if m == message) =>
        {
            Some(out.capacity())
        }
        _ => None,
    };
    match capacity {
        Some(capacity) => Ok((Some(result), capacity)),
        None => Err(not_a(STEP_RESULT, shape, model)),
    }
}

/// The refusal of the definition `name`, which is not a `what`.
fn not_a(name: &str, what: &str, model: &TlaModel) -> SubsetError {
    let module = model.module();
    let location = module
        .definition(name)
        .map(|def| module.definition_location(def));
    SubsetError::new(
        Refusal::UnsupportedType(format!("{name}, which is not a {what}")),
        location,
    )
}
