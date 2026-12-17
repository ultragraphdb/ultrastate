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
// Content:    sha256 522aab9f6a1b292194d9a357bd1df58fa077e8c1b5a5c595eec457b76dc6333b

//! The cluster of `RaftSessionsCluster.tla`: its state `RaftSessionsCluster`, its actions and its step `next`.

mod action;
mod command;
mod command_seq2;
mod message_set;
mod raft_sessions_cluster_actions;
mod raft_sessions_cluster_claims;
mod raft_sessions_cluster_next;
use crate::{init_node, Node, Set, SERVER};
pub use action::Action;
pub use command::Command;
pub use command_seq2::CommandSeq2;
pub use message_set::MessageSet;

/// The state of the cluster of `RaftSessionsCluster.tla`: its `VARIABLES` (RaftSessionsCluster.tla:22).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RaftSessionsCluster {
    /// `nodes` (RaftSessionsCluster.tla:29).
    nodes: [Node; 2],
    /// `net` (RaftSessionsCluster.tla:30).
    net: MessageSet,
    /// `log` (RaftSessionsCluster.tla:31).
    log: CommandSeq2,
    /// `ran` (RaftSessionsCluster.tla:32).
    ran: Set,
    /// `skipped` (RaftSessionsCluster.tla:33).
    skipped: Set,
    /// `agreed` (RaftSessionsCluster.tla:34).
    agreed: bool,
}

impl RaftSessionsCluster {
    /// `Init` (RaftSessionsCluster.tla:36): the initial state, the only one `Init` admits.
    #[must_use]
    pub fn init() -> Self {
        Self {
            nodes: SERVER.map(init_node),
            net: MessageSet::EMPTY,
            log: CommandSeq2::EMPTY,
            ran: 0,
            skipped: 0,
            agreed: true,
        }
    }

    /// `nodes` (RaftSessionsCluster.tla:29).
    #[must_use]
    pub fn nodes(&self) -> &[Node; 2] {
        &self.nodes
    }

    /// `net` (RaftSessionsCluster.tla:30).
    #[must_use]
    pub fn net(&self) -> MessageSet {
        self.net
    }

    /// `log` (RaftSessionsCluster.tla:31).
    #[must_use]
    pub fn log(&self) -> CommandSeq2 {
        self.log
    }

    /// `ran` (RaftSessionsCluster.tla:32).
    #[must_use]
    pub fn ran(&self) -> Set {
        self.ran
    }

    /// `skipped` (RaftSessionsCluster.tla:33).
    #[must_use]
    pub fn skipped(&self) -> Set {
        self.skipped
    }

    /// `agreed` (RaftSessionsCluster.tla:34).
    #[must_use]
    pub fn agreed(&self) -> bool {
        self.agreed
    }
}
