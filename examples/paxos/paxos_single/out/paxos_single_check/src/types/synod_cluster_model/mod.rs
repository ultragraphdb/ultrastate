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
// Content:    sha256 958ae69b44e417d145c3b915450dcfb708df31d9a13e34f98d0471fb9ac5a1d2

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
    /// The file name of the model's configuration.
    pub const CONFIG: &'static str = "MCSynodCluster.cfg";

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
