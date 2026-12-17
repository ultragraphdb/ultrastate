// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 d9c8c0a885a8d36a1253c2e7537c021e24acc37b26e46b800d7df86479c1ffce

//! The type `RaftSessionsClusterModel`.

use raft_sessions::{Action, RaftSessionsCluster};
use ultrastate_sweep::{Model, Property};

/// The cluster of `RaftSessionsCluster.tla` as an `ultrastate_sweep` model:
/// `RaftSessionsCluster::init`, the actions of a state and `next`, with the invariants the core
/// translates as properties: `RunsOnce`, `SameEffect`, `NothingLost`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct RaftSessionsClusterModel;

impl RaftSessionsClusterModel {
    /// The file name of the model's configuration.
    pub const CONFIG: &'static str = "MCRaftSessionsCluster.cfg";

    /// The variables of `RaftSessionsCluster.tla`, in the order it declares them.
    pub const VARIABLES: [&'static str; 6] = ["nodes", "net", "log", "ran", "skipped", "agreed"];
}

impl Model for RaftSessionsClusterModel {
    type State = RaftSessionsCluster;
    type Action = Action;

    fn init_states(&self) -> Vec<RaftSessionsCluster> {
        vec![RaftSessionsCluster::init()]
    }

    fn actions(&self, state: &RaftSessionsCluster, actions: &mut Vec<Action>) {
        actions.extend(state.actions());
    }

    fn next_state(
        &self,
        last_state: &RaftSessionsCluster,
        action: Action,
    ) -> Option<RaftSessionsCluster> {
        last_state.next(action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("RunsOnce", |_, s: &RaftSessionsCluster| s.runs_once()),
            Property::always("SameEffect", |_, s: &RaftSessionsCluster| s.same_effect()),
            Property::always("NothingLost", |_, s: &RaftSessionsCluster| s.nothing_lost()),
        ]
    }
}
