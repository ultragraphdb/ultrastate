// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:47:30 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/spec/RaftServer.tla
// Inputs:     sha256 7a4bc257716eec3bf1da0e03e67465dc31589a402b74ebbb5426e540c65f7740
// Commit:     6eb8b1d88552 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/spec examples/raft/spec/MCRaftCluster.cfg examples/raft/out
// Content:    sha256 653c76d25a311c952384dc582ecfcaf52065d2b68b5f813dd2fdbe8a308d1d96

//! The cluster of `RaftCluster.tla`: its state `RaftCluster`, its actions and its step `next`.

mod action;
mod index_term_term_value_set;
mod index_term_value_set;
mod message_set;
mod raft_cluster_actions;
mod raft_cluster_claims;
mod raft_cluster_next;
mod term_server_set;
use crate::{init_node, Node, SERVER};
pub use action::Action;
pub use index_term_term_value_set::IndexTermTermValueSet;
pub use index_term_value_set::IndexTermValueSet;
pub use message_set::MessageSet;
pub use term_server_set::TermServerSet;

/// The state of the cluster of `RaftCluster.tla`: its `VARIABLES` (RaftCluster.tla:22).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RaftCluster {
    /// `nodes` (RaftCluster.tla:38).
    nodes: [Node; 3],
    /// `net` (RaftCluster.tla:39).
    net: MessageSet,
    /// `elected` (RaftCluster.tla:40).
    elected: TermServerSet,
    /// `committed` (RaftCluster.tla:41).
    committed: IndexTermTermValueSet,
    /// `applied` (RaftCluster.tla:42).
    applied: IndexTermValueSet,
}

impl RaftCluster {
    /// `Init` (RaftCluster.tla:44): the initial state, the only one `Init` admits.
    #[must_use]
    pub fn init() -> Self {
        Self {
            nodes: SERVER.map(init_node),
            net: MessageSet::EMPTY,
            elected: TermServerSet::EMPTY,
            committed: IndexTermTermValueSet::EMPTY,
            applied: IndexTermValueSet::EMPTY,
        }
    }

    /// `nodes` (RaftCluster.tla:38).
    #[must_use]
    pub fn nodes(&self) -> &[Node; 3] {
        &self.nodes
    }

    /// `net` (RaftCluster.tla:39).
    #[must_use]
    pub fn net(&self) -> MessageSet {
        self.net
    }

    /// `elected` (RaftCluster.tla:40).
    #[must_use]
    pub fn elected(&self) -> TermServerSet {
        self.elected
    }

    /// `committed` (RaftCluster.tla:41).
    #[must_use]
    pub fn committed(&self) -> IndexTermTermValueSet {
        self.committed
    }

    /// `applied` (RaftCluster.tla:42).
    #[must_use]
    pub fn applied(&self) -> IndexTermValueSet {
        self.applied
    }
}
