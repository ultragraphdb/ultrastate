// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 48033777f833ee89eb0bd9a652c8e6aaac839748b7ebd2ecf737dbb87d37d2ef

//! The cluster of `ElectionCluster.tla`: its state `ElectionCluster`, its actions and its step `next`.

mod action;
mod election_cluster_actions;
mod election_cluster_claims;
mod election_cluster_next;
mod message_set;
use crate::{init_node, Node, ID};
pub use action::Action;
pub use message_set::MessageSet;

/// The state of the cluster of `ElectionCluster.tla`: its `VARIABLES` (ElectionCluster.tla:14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ElectionCluster {
    /// `nodes` (ElectionCluster.tla:19).
    nodes: [Node; 3],
    /// `net` (ElectionCluster.tla:20).
    net: MessageSet,
}

impl ElectionCluster {
    /// `Init` (ElectionCluster.tla:22): the initial state, the only one `Init` admits.
    #[must_use]
    pub fn init() -> Self {
        Self {
            nodes: ID.map(init_node),
            net: MessageSet::EMPTY,
        }
    }

    /// `nodes` (ElectionCluster.tla:19).
    #[must_use]
    pub fn nodes(&self) -> &[Node; 3] {
        &self.nodes
    }

    /// `net` (ElectionCluster.tla:20).
    #[must_use]
    pub fn net(&self) -> MessageSet {
        self.net
    }
}
