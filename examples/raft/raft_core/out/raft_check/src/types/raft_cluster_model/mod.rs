// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:50 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     04b8e772c7e5 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 f21cee452ffb3c1a43c93b96dfc3927ece0208488ea756985aaee7cff5992090

//! The type `RaftClusterModel`.

use raft::{Action, RaftCluster};
use ultrastate_sweep::{Model, Property};

/// The cluster of `RaftCluster.tla` as an `ultrastate_sweep` model: `RaftCluster::init`, the
/// actions of a state and `next`, with the invariants the core translates as properties:
/// `ElectionSafety`, `LogMatching`, `LeaderCompleteness`, `AppliedCommitted`, `StateMachineSafety`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct RaftClusterModel;

impl RaftClusterModel {
    /// The file name of the model's configuration.
    pub const CONFIG: &'static str = "MCRaftCluster.cfg";

    /// The variables of `RaftCluster.tla`, in the order it declares them.
    pub const VARIABLES: [&'static str; 6] = [
        "nodes",
        "net",
        "elected",
        "inherited",
        "committed",
        "applied",
    ];
}

impl Model for RaftClusterModel {
    type State = RaftCluster;
    type Action = Action;

    fn init_states(&self) -> Vec<RaftCluster> {
        vec![RaftCluster::init()]
    }

    fn actions(&self, state: &RaftCluster, actions: &mut Vec<Action>) {
        actions.extend(state.actions());
    }

    fn next_state(&self, last_state: &RaftCluster, action: Action) -> Option<RaftCluster> {
        last_state.next(action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("ElectionSafety", |_, s: &RaftCluster| s.election_safety()),
            Property::always("LogMatching", |_, s: &RaftCluster| s.log_matching()),
            Property::always("LeaderCompleteness", |_, s: &RaftCluster| {
                s.leader_completeness()
            }),
            Property::always("AppliedCommitted", |_, s: &RaftCluster| {
                s.applied_committed()
            }),
            Property::always("StateMachineSafety", |_, s: &RaftCluster| {
                s.state_machine_safety()
            }),
        ]
    }
}
