// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 9c0491072d520bb99568224b1ce2d3e4e47f2f71f9f32074061f17fd77b740c1

//! The type `Action`.

use crate::Event;

/// An action of the cluster: the node `node` of `Priest` takes `event`, as `Take(p, e)`
/// (SynodCluster.tla:33).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Action {
    /// The node, of `Priest`.
    node: i32,
    /// The event.
    event: Event,
}

impl Action {
    /// The node `node` taking `event`.
    pub(crate) fn new(node: i32, event: Event) -> Self {
        Self { node, event }
    }

    /// The node, of `Priest`.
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
