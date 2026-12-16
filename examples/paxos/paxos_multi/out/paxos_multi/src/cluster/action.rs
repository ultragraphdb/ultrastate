// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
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
