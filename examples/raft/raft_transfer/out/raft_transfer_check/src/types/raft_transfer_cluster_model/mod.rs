// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 96d6dca201fd9b820cde7f4e531a2a98d3cda1eb89c02a1396c2ba0b91804ace

//! The type `RaftTransferClusterModel`.

use raft_transfer::{Action, RaftTransferCluster};
use ultrastate_sweep::{Model, Property};

/// The cluster of `RaftTransferCluster.tla` as an `ultrastate_sweep` model:
/// `RaftTransferCluster::init`, the actions of a state and `next`, with the invariants the core
/// translates as properties: `EndsWithItsTerm`, `StandsWhenReady`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct RaftTransferClusterModel;

impl RaftTransferClusterModel {
    /// The file name of the model's configuration.
    pub const CONFIG: &'static str = "MCRaftTransferCluster.cfg";

    /// The variables of `RaftTransferCluster.tla`, in the order it declares them.
    pub const VARIABLES: [&'static str; 4] = ["nodes", "net", "begun", "held"];
}

impl Model for RaftTransferClusterModel {
    type State = RaftTransferCluster;
    type Action = Action;

    fn init_states(&self) -> Vec<RaftTransferCluster> {
        vec![RaftTransferCluster::init()]
    }

    fn actions(&self, state: &RaftTransferCluster, actions: &mut Vec<Action>) {
        actions.extend(state.actions());
    }

    fn next_state(
        &self,
        last_state: &RaftTransferCluster,
        action: Action,
    ) -> Option<RaftTransferCluster> {
        last_state.next(action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("EndsWithItsTerm", |_, s: &RaftTransferCluster| {
                s.ends_with_its_term()
            }),
            Property::always("StandsWhenReady", |_, s: &RaftTransferCluster| {
                s.stands_when_ready()
            }),
        ]
    }
}
