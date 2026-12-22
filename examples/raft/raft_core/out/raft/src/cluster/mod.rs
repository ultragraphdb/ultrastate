// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 4591ae4ac359785c19a94df4420cd7d229dc18095ed20cf0769a505f94879594

//! The cluster of `RaftCluster.tla`: its state `RaftCluster`, its actions and its step `next`.

mod action;
mod index_term_value_set;
mod message_set;
mod raft_cluster_actions;
mod raft_cluster_claims;
mod raft_cluster_next;
mod term_index_term_value_set;
mod term_server_set;
use crate::{init_node, Node, SERVER};
pub use action::Action;
pub use index_term_value_set::IndexTermValueSet;
pub use message_set::MessageSet;
pub use term_index_term_value_set::TermIndexTermValueSet;
pub use term_server_set::TermServerSet;

/// The state of the cluster of `RaftCluster.tla`: its `VARIABLES` (RaftCluster.tla:32).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RaftCluster {
    /// `nodes` (RaftCluster.tla:63).
    nodes: [Node; 3],
    /// `net` (RaftCluster.tla:64).
    net: MessageSet,
    /// `elected` (RaftCluster.tla:65).
    elected: TermServerSet,
    /// `leaderLog` (RaftCluster.tla:66).
    leader_log: TermIndexTermValueSet,
    /// `applied` (RaftCluster.tla:67).
    applied: IndexTermValueSet,
}

impl RaftCluster {
    /// `Init` (RaftCluster.tla:69): the initial state, the only one `Init` admits.
    #[must_use]
    pub fn init() -> Self {
        Self {
            nodes: SERVER.map(init_node),
            net: MessageSet::EMPTY,
            elected: TermServerSet::EMPTY,
            leader_log: TermIndexTermValueSet::EMPTY,
            applied: IndexTermValueSet::EMPTY,
        }
    }

    /// `nodes` (RaftCluster.tla:63).
    #[must_use]
    pub fn nodes(&self) -> &[Node; 3] {
        &self.nodes
    }

    /// `net` (RaftCluster.tla:64).
    #[must_use]
    pub fn net(&self) -> MessageSet {
        self.net
    }

    /// `elected` (RaftCluster.tla:65).
    #[must_use]
    pub fn elected(&self) -> TermServerSet {
        self.elected
    }

    /// `leaderLog` (RaftCluster.tla:66).
    #[must_use]
    pub fn leader_log(&self) -> TermIndexTermValueSet {
        self.leader_log
    }

    /// `applied` (RaftCluster.tla:67).
    #[must_use]
    pub fn applied(&self) -> IndexTermValueSet {
        self.applied
    }
}
