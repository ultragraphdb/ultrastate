// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 2b656d1efa7d0e3b1ae2f7081e2e58620c8374582e5ffc927e56e2aa37604bdd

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

/// The state of the cluster of `SynodCluster.tla`, its variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SynodCluster {
    /// `nodes`.
    nodes: [Node; 3],
    /// `net`.
    net: MessageSet,
    /// `votes`.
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

    /// `nodes`.
    #[must_use]
    pub fn nodes(&self) -> &[Node; 3] {
        &self.nodes
    }

    /// `net`.
    #[must_use]
    pub fn net(&self) -> MessageSet {
        self.net
    }

    /// `votes`.
    #[must_use]
    pub fn votes(&self) -> &[BallotDecreeSet; 3] {
        &self.votes
    }
}
