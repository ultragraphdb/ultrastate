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
// Content:    sha256 372f4a2d2e2c0ea534f6d89600fdc1fe17e4ed634dd3198e2358630622a07a68

//! The cluster of `RaftReadsCluster.tla`: its state `RaftReadsCluster`, its actions and its step `next`.

mod action;
mod message_set;
mod raft_reads_cluster_actions;
mod raft_reads_cluster_claims;
mod raft_reads_cluster_next;
mod server_term_read_server_set;
mod server_term_read_set;
use crate::{init_node, Node, SERVER};
pub use action::Action;
pub use message_set::MessageSet;
pub use server_term_read_server_set::ServerTermReadServerSet;
pub use server_term_read_set::ServerTermReadSet;

/// The state of the cluster of `RaftReadsCluster.tla`: its `VARIABLES` (RaftReadsCluster.tla:22).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RaftReadsCluster {
    /// `nodes` (RaftReadsCluster.tla:27).
    nodes: [Node; 3],
    /// `net` (RaftReadsCluster.tla:28).
    net: MessageSet,
    /// `asked` (RaftReadsCluster.tla:29).
    asked: ServerTermReadSet,
    /// `still` (RaftReadsCluster.tla:30).
    still: ServerTermReadServerSet,
    /// `answered` (RaftReadsCluster.tla:31).
    answered: ServerTermReadSet,
}

impl RaftReadsCluster {
    /// `Init` (RaftReadsCluster.tla:33): the initial state, the only one `Init` admits.
    #[must_use]
    pub fn init() -> Self {
        Self {
            nodes: SERVER.map(init_node),
            net: MessageSet::EMPTY,
            asked: ServerTermReadSet::EMPTY,
            still: ServerTermReadServerSet::EMPTY,
            answered: ServerTermReadSet::EMPTY,
        }
    }

    /// `nodes` (RaftReadsCluster.tla:27).
    #[must_use]
    pub fn nodes(&self) -> &[Node; 3] {
        &self.nodes
    }

    /// `net` (RaftReadsCluster.tla:28).
    #[must_use]
    pub fn net(&self) -> MessageSet {
        self.net
    }

    /// `asked` (RaftReadsCluster.tla:29).
    #[must_use]
    pub fn asked(&self) -> ServerTermReadSet {
        self.asked
    }

    /// `still` (RaftReadsCluster.tla:30).
    #[must_use]
    pub fn still(&self) -> ServerTermReadServerSet {
        self.still
    }

    /// `answered` (RaftReadsCluster.tla:31).
    #[must_use]
    pub fn answered(&self) -> ServerTermReadSet {
        self.answered
    }
}
