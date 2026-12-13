// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils::typer::Typer;
use crate::{IntDomain, RecordType, Refusal, SubsetError, TlaModel, TlaType, UnionType};

/// The types of a node specification: the record `Node`, the unions `Event` and `Message`, and
/// every named integer domain they use, each with its bounds and its sentinel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeTypes {
    node: RecordType,
    event: UnionType,
    message: UnionType,
    domains: Vec<IntDomain>,
}

impl NodeTypes {
    /// The types `model` defines.
    ///
    /// # Errors
    /// A [`SubsetError`] when a definition is missing, or `Node` is not a set of records, or
    /// `Event` or `Message` not a union of tagged record sets, or a domain has no type.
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
        Ok(Self {
            node,
            event,
            message,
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
