// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 f282c8ce8bc116d39ddd9e6a2033966d9246d6d586dd490ea8650121673328df

//! The cluster of `SynodCluster.tla`: its state `SynodCluster`, its actions and its step `next`.

mod action;
mod ballot_decree_set;
mod message_set;
mod synod_cluster_actions;
mod synod_cluster_claims;
mod synod_cluster_next;
use crate::{init_node, Node, PRIEST};
pub use action::Action;
pub use ballot_decree_set::BallotDecreeSet;
pub use message_set::MessageSet;

/// The state of the cluster of `SynodCluster.tla`: its `VARIABLES` (SynodCluster.tla:17).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SynodCluster {
    /// `nodes` (SynodCluster.tla:22).
    nodes: [Node; 3],
    /// `net` (SynodCluster.tla:23).
    net: MessageSet,
    /// `votes` (SynodCluster.tla:24).
    votes: [BallotDecreeSet; 3],
}

impl SynodCluster {
    /// `Init` (SynodCluster.tla:26): the initial state, the only one `Init` admits.
    #[must_use]
    pub fn init() -> Self {
        Self {
            nodes: PRIEST.map(init_node),
            net: MessageSet::EMPTY,
            votes: PRIEST.map(|_| BallotDecreeSet::EMPTY),
        }
    }

    /// `nodes` (SynodCluster.tla:22).
    #[must_use]
    pub fn nodes(&self) -> &[Node; 3] {
        &self.nodes
    }

    /// `net` (SynodCluster.tla:23).
    #[must_use]
    pub fn net(&self) -> MessageSet {
        self.net
    }

    /// `votes` (SynodCluster.tla:24).
    #[must_use]
    pub fn votes(&self) -> &[BallotDecreeSet; 3] {
        &self.votes
    }
}
