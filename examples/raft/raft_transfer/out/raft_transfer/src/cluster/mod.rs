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
// Content:    sha256 400c1328abc2d367042fdb82ba5d6dcab2f306f199a11d6a3cdfd9d144d04454

//! The cluster of `RaftTransferCluster.tla`: its state `RaftTransferCluster`, its actions and its step `next`.

mod action;
mod message_set;
mod raft_transfer_cluster_actions;
mod raft_transfer_cluster_claims;
mod raft_transfer_cluster_next;
mod term_server_server_set;
mod term_server_set;
use crate::{init_node, Node, SERVER};
pub use action::Action;
pub use message_set::MessageSet;
pub use term_server_server_set::TermServerServerSet;
pub use term_server_set::TermServerSet;

/// The state of the cluster of `RaftTransferCluster.tla`: its `VARIABLES` (RaftTransferCluster.tla:21).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RaftTransferCluster {
    /// `nodes` (RaftTransferCluster.tla:26).
    nodes: [Node; 2],
    /// `net` (RaftTransferCluster.tla:27).
    net: MessageSet,
    /// `begun` (RaftTransferCluster.tla:28).
    begun: TermServerServerSet,
    /// `held` (RaftTransferCluster.tla:29).
    held: TermServerSet,
}

impl RaftTransferCluster {
    /// `Init` (RaftTransferCluster.tla:31): the initial state, the only one `Init` admits.
    #[must_use]
    pub fn init() -> Self {
        Self {
            nodes: SERVER.map(init_node),
            net: MessageSet::EMPTY,
            begun: TermServerServerSet::EMPTY,
            held: TermServerSet::EMPTY,
        }
    }

    /// `nodes` (RaftTransferCluster.tla:26).
    #[must_use]
    pub fn nodes(&self) -> &[Node; 2] {
        &self.nodes
    }

    /// `net` (RaftTransferCluster.tla:27).
    #[must_use]
    pub fn net(&self) -> MessageSet {
        self.net
    }

    /// `begun` (RaftTransferCluster.tla:28).
    #[must_use]
    pub fn begun(&self) -> TermServerServerSet {
        self.begun
    }

    /// `held` (RaftTransferCluster.tla:29).
    #[must_use]
    pub fn held(&self) -> TermServerSet {
        self.held
    }
}
