// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 03:47:57 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     13ebacbf87e5 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 7040b074117101c9ad6b28f410d19fd66d37ca2d75c5a7efde15db614e608ffc

//! The type `SynodClusterModel`.

use paxos_single::{Action, SynodCluster};
use ultrastate_sweep::{Model, Property};

/// The cluster of `SynodCluster.tla` as an `ultrastate_sweep` model: `SynodCluster::init`, the
/// actions of a state and `next`, with the invariants the core translates as properties:
/// `Consistent`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct SynodClusterModel;

impl SynodClusterModel {
    /// The model's configuration, as a path from this crate's folder.
    pub const CONFIG: &'static str = "../../spec/MCSynodCluster.cfg";

    /// The variables of `SynodCluster.tla`, in the order it declares them.
    pub const VARIABLES: [&'static str; 3] = ["nodes", "net", "votes"];
}

impl Model for SynodClusterModel {
    type State = SynodCluster;
    type Action = Action;

    fn init_states(&self) -> Vec<SynodCluster> {
        vec![SynodCluster::init()]
    }

    fn actions(&self, state: &SynodCluster, actions: &mut Vec<Action>) {
        actions.extend(state.actions());
    }

    fn next_state(&self, last_state: &SynodCluster, action: Action) -> Option<SynodCluster> {
        last_state.next(action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always("Consistent", |_, s: &SynodCluster| {
            s.consistent()
        })]
    }
}
