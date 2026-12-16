// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:54:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 f1b297c094aae60faa23cc7ba2b18033f166e6b0fd63e805ba15fbd2d2ba6aad
// Commit:     d7e03d915223 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 2ab5a0d322b2172b20fdfb1f57a2c391d96ef1b9f0bdd98ac4b9de7d18945e81

//! The type `Action`.

use crate::Event;

/// An action of the cluster: the node `node` of `Legislator` takes `event`, as `Take(p, e)`
/// (ParliamentCluster.tla:43).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Action {
    /// The node, of `Legislator`.
    node: i32,
    /// The event.
    event: Event,
}

impl Action {
    /// The node `node` taking `event`.
    pub(crate) fn new(node: i32, event: Event) -> Self {
        Self { node, event }
    }

    /// The node, of `Legislator`.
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
