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
// Content:    sha256 6632f29734573c0caa84915ce040da34dde64a068b80fcb564e0e6308869f2a6

//! The cluster of `RaftCluster.tla`: its state `RaftCluster`, its actions and its step `next`.

mod action;
mod index_term_term_value_set;
mod index_term_value_set;
mod message_set;
mod raft_cluster_actions;
mod raft_cluster_claims;
mod raft_cluster_next;
mod term_index_term_value_set;
mod term_server_set;
use crate::{init_node, Node, SERVER};
pub use action::Action;
pub use index_term_term_value_set::IndexTermTermValueSet;
pub use index_term_value_set::IndexTermValueSet;
pub use message_set::MessageSet;
pub use term_index_term_value_set::TermIndexTermValueSet;
pub use term_server_set::TermServerSet;

/// The state of the cluster of `RaftCluster.tla`: its `VARIABLES` (RaftCluster.tla:29).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RaftCluster {
    /// `nodes` (RaftCluster.tla:65).
    nodes: [Node; 3],
    /// `net` (RaftCluster.tla:66).
    net: MessageSet,
    /// `elected` (RaftCluster.tla:67).
    elected: TermServerSet,
    /// `inherited` (RaftCluster.tla:68).
    inherited: TermIndexTermValueSet,
    /// `committed` (RaftCluster.tla:69).
    committed: IndexTermTermValueSet,
    /// `applied` (RaftCluster.tla:70).
    applied: IndexTermValueSet,
}

impl RaftCluster {
    /// `Init` (RaftCluster.tla:72): the initial state, the only one `Init` admits.
    #[must_use]
    pub fn init() -> Self {
        Self {
            nodes: SERVER.map(init_node),
            net: MessageSet::EMPTY,
            elected: TermServerSet::EMPTY,
            inherited: TermIndexTermValueSet::EMPTY,
            committed: IndexTermTermValueSet::EMPTY,
            applied: IndexTermValueSet::EMPTY,
        }
    }

    /// `nodes` (RaftCluster.tla:65).
    #[must_use]
    pub fn nodes(&self) -> &[Node; 3] {
        &self.nodes
    }

    /// `net` (RaftCluster.tla:66).
    #[must_use]
    pub fn net(&self) -> MessageSet {
        self.net
    }

    /// `elected` (RaftCluster.tla:67).
    #[must_use]
    pub fn elected(&self) -> TermServerSet {
        self.elected
    }

    /// `inherited` (RaftCluster.tla:68).
    #[must_use]
    pub fn inherited(&self) -> TermIndexTermValueSet {
        self.inherited
    }

    /// `committed` (RaftCluster.tla:69).
    #[must_use]
    pub fn committed(&self) -> IndexTermTermValueSet {
        self.committed
    }

    /// `applied` (RaftCluster.tla:70).
    #[must_use]
    pub fn applied(&self) -> IndexTermValueSet {
        self.applied
    }
}
