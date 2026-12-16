// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 4b93f3bd8691c03b22bdbb64b645cdd924b61aaf92e672cc6aa897538f78b0cb

//! The cluster of `VsrCluster.tla`: its state `VsrCluster`, its actions and its step `next`.

mod action;
mod commitment;
mod commitment_seq1;
mod message_set;
mod vsr_cluster_actions;
mod vsr_cluster_claims;
mod vsr_cluster_next;
use crate::{init_node, Node, REPLICA};
pub use action::Action;
pub use commitment::Commitment;
pub use commitment_seq1::CommitmentSeq1;
pub use message_set::MessageSet;

/// The state of the cluster of `VsrCluster.tla`: its `VARIABLES` (VsrCluster.tla:18).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VsrCluster {
    /// `nodes` (VsrCluster.tla:25).
    nodes: [Node; 3],
    /// `net` (VsrCluster.tla:26).
    net: MessageSet,
    /// `committed` (VsrCluster.tla:27).
    committed: CommitmentSeq1,
}

impl VsrCluster {
    /// `Init` (VsrCluster.tla:29): the initial state, the only one `Init` admits.
    #[must_use]
    pub fn init() -> Self {
        Self {
            nodes: REPLICA.map(init_node),
            net: MessageSet::EMPTY,
            committed: CommitmentSeq1::EMPTY,
        }
    }

    /// `nodes` (VsrCluster.tla:25).
    #[must_use]
    pub fn nodes(&self) -> &[Node; 3] {
        &self.nodes
    }

    /// `net` (VsrCluster.tla:26).
    #[must_use]
    pub fn net(&self) -> MessageSet {
        self.net
    }

    /// `committed` (VsrCluster.tla:27).
    #[must_use]
    pub fn committed(&self) -> CommitmentSeq1 {
        self.committed
    }
}
