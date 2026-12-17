// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 fcc00d64045328ebd0d82d9dba6f13966608afa8381a65e3893332546cdc4304

//! The type `Action`.

use crate::Event;

/// An action of the cluster: the node `node` of `Id` takes `event`, as `Take(p, e)`
/// (ElectionCluster.tla:27).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Action {
    /// The node, of `Id`.
    node: i32,
    /// The event.
    event: Event,
}

impl Action {
    /// The node `node` taking `event`.
    pub(crate) fn new(node: i32, event: Event) -> Self {
        Self { node, event }
    }

    /// The node, of `Id`.
    #[must_use]
    pub fn node(self) -> i32 {
        self.node
    }

    /// The event.
    #[must_use]
    pub fn event(self) -> Event {
        self.event
    }
}
