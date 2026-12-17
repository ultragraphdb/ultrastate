// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 3c4646d57be955c657c6901804e46b0d8e2173818ef3eaa460f36b615ab71837

//! The type `RaftReadsClusterModel`.

use raft_reads::{Action, RaftReadsCluster};
use ultrastate_sweep::{Model, Property};

/// The cluster of `RaftReadsCluster.tla` as an `ultrastate_sweep` model: `RaftReadsCluster::init`,
/// the actions of a state and `next`, with the invariants the core translates as properties:
/// `MajorityWasStillThere`, `EndsWithItsTerm`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct RaftReadsClusterModel;

impl RaftReadsClusterModel {
    /// The file name of the model's configuration.
    pub const CONFIG: &'static str = "MCRaftReadsCluster.cfg";

    /// The variables of `RaftReadsCluster.tla`, in the order it declares them.
    pub const VARIABLES: [&'static str; 5] = ["nodes", "net", "asked", "still", "answered"];
}

impl Model for RaftReadsClusterModel {
    type State = RaftReadsCluster;
    type Action = Action;

    fn init_states(&self) -> Vec<RaftReadsCluster> {
        vec![RaftReadsCluster::init()]
    }

    fn actions(&self, state: &RaftReadsCluster, actions: &mut Vec<Action>) {
        actions.extend(state.actions());
    }

    fn next_state(
        &self,
        last_state: &RaftReadsCluster,
        action: Action,
    ) -> Option<RaftReadsCluster> {
        last_state.next(action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("MajorityWasStillThere", |_, s: &RaftReadsCluster| {
                s.majority_was_still_there()
            }),
            Property::always("EndsWithItsTerm", |_, s: &RaftReadsCluster| {
                s.ends_with_its_term()
            }),
        ]
    }
}
