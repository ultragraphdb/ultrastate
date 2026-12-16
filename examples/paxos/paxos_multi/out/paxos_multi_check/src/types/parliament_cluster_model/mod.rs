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
// Content:    sha256 fe3776aecf73c37e7ca4affc42282499fa425c4b02b1d638121b48bc7a58bbff

//! The type `ParliamentClusterModel`.

use paxos_multi::{Action, ParliamentCluster};
use ultrastate_sweep::{Model, Property};

/// The cluster of `ParliamentCluster.tla` as an `ultrastate_sweep` model:
/// `ParliamentCluster::init`, the actions of a state and `next`, with the invariants the core
/// translates as properties: `Consistent`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ParliamentClusterModel;

impl ParliamentClusterModel {
    /// The file name of the model's configuration.
    pub const CONFIG: &'static str = "MCParliamentCluster.cfg";

    /// The variables of `ParliamentCluster.tla`, in the order it declares them.
    pub const VARIABLES: [&'static str; 3] = ["nodes", "net", "votes"];
}

impl Model for ParliamentClusterModel {
    type State = ParliamentCluster;
    type Action = Action;

    fn init_states(&self) -> Vec<ParliamentCluster> {
        vec![ParliamentCluster::init()]
    }

    fn actions(&self, state: &ParliamentCluster, actions: &mut Vec<Action>) {
        actions.extend(state.actions());
    }

    fn next_state(
        &self,
        last_state: &ParliamentCluster,
        action: Action,
    ) -> Option<ParliamentCluster> {
        last_state.next(action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always(
            "Consistent",
            |_, s: &ParliamentCluster| s.consistent(),
        )]
    }
}
