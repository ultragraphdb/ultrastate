// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{RustType, TypeItem};

/// The items of a generated cluster: its state struct with `init` and the getters, the action
/// type and the bitset structs, and the `impl` blocks of its actions, its step `next` and its
/// claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedCluster {
    name: String,
    source_module: String,
    types: Vec<TypeItem>,
    state: String,
    events: Option<(String, String)>,
    impls: Vec<(String, String)>,
    claims: Vec<String>,
    left: Vec<String>,
    variables: Vec<(String, RustType, String)>,
    nodes: String,
}

/// The parts [`GeneratedCluster::new`] takes, by name.
pub(crate) struct ClusterParts {
    /// The state struct's name.
    pub name: String,
    /// The module that defines `Next`.
    pub source_module: String,
    /// The action type and the bitset structs.
    pub types: Vec<TypeItem>,
    /// The state struct, `init` and the getters.
    pub state: String,
    /// The constant of the local events, by name, when the crate lacks it.
    pub events: Option<(String, String)>,
    /// The other `impl` blocks of the state struct, by file suffix.
    pub impls: Vec<(String, String)>,
    /// The claims printed as predicates.
    pub claims: Vec<String>,
    /// The claims left to the checks.
    pub left: Vec<String>,
    /// The state variables in declaration order: field name, type and `TLA+` name.
    pub variables: Vec<(String, RustType, String)>,
    /// The field name of the nodes.
    pub nodes: String,
}

impl GeneratedCluster {
    pub(crate) fn new(parts: ClusterParts) -> Self {
        Self {
            name: parts.name,
            source_module: parts.source_module,
            types: parts.types,
            state: parts.state,
            events: parts.events,
            impls: parts.impls,
            claims: parts.claims,
            left: parts.left,
            variables: parts.variables,
            nodes: parts.nodes,
        }
    }

    /// The parts [`GeneratedCluster::new`] took.
    pub(crate) fn into_parts(self) -> ClusterParts {
        ClusterParts {
            name: self.name,
            source_module: self.source_module,
            types: self.types,
            state: self.state,
            events: self.events,
            impls: self.impls,
            claims: self.claims,
            left: self.left,
            variables: self.variables,
            nodes: self.nodes,
        }
    }

    /// The state struct's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The module of the specification that defines `Next`.
    #[must_use]
    pub fn source_module(&self) -> &str {
        &self.source_module
    }

    /// The action type and the bitset structs.
    #[must_use]
    pub fn types(&self) -> &[TypeItem] {
        &self.types
    }

    /// The state struct, `init` and the getters.
    #[must_use]
    pub fn state(&self) -> &str {
        &self.state
    }

    /// The constant of the local events, by name with its code, when the local events are other
    /// than `LocalEvent`, whose constant `LOCAL_EVENT` the crate holds.
    #[must_use]
    pub fn events(&self) -> Option<&(String, String)> {
        self.events.as_ref()
    }

    /// The other `impl` blocks of the state struct, by file suffix: `actions`, `next`, and
    /// `claims` when a claim is printed.
    #[must_use]
    pub fn impls(&self) -> &[(String, String)] {
        &self.impls
    }

    /// The configuration's claims printed as predicates.
    #[must_use]
    pub fn claims(&self) -> &[String] {
        &self.claims
    }

    /// The configuration's claims the generated code does not decide, left to the checks.
    #[must_use]
    pub fn left(&self) -> &[String] {
        &self.left
    }

    /// The state variables in the order the specification declares them: each one's field
    /// name, which is also its getter's, its type, and its `TLA+` name.
    #[must_use]
    pub fn variables(&self) -> &[(String, RustType, String)] {
        &self.variables
    }

    /// The field name of the nodes, a function from the node identities to `Node`.
    #[must_use]
    pub fn nodes(&self) -> &str {
        &self.nodes
    }
}
