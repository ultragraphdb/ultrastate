// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 d8b0783a45bfd0490207642de16d94cd94780a5dd539c8e4ec68c30d700f0efa

//! The type `Action`.

use crate::Event;

/// An action of the cluster: the node `node` of `Replica` takes `event`, as `Take(p, e)`
/// (VsrCluster.tla:44).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Action {
    /// The node, of `Replica`.
    node: i32,
    /// The event.
    event: Event,
}

impl Action {
    /// The node `node` taking `event`.
    pub(crate) fn new(node: i32, event: Event) -> Self {
        Self { node, event }
    }

    /// The node, of `Replica`.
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
