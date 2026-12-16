// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 02:36:13 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla (ultrastate 8ff7e12dc89a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 8d8d268873407418f4a2593779eff3da2b52b2414de8fb5743decae0eafcd39e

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
    /// The model's configuration, as a path from this crate's folder.
    pub const CONFIG: &'static str = "../../spec/MCParliamentCluster.cfg";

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
