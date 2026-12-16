// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:54:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 f1b297c094aae60faa23cc7ba2b18033f166e6b0fd63e805ba15fbd2d2ba6aad
// Commit:     d7e03d915223 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 b86141627d73a146e2cec56daf009e9a28e6ab2d013bced9c0798d2690cd4236

//! The cluster of `ParliamentCluster.tla`: its state `ParliamentCluster`, its actions and its step `next`.

mod action;
mod ballot_decree_set;
mod message_set;
mod parliament_cluster_actions;
mod parliament_cluster_claims;
mod parliament_cluster_next;
use crate::{init_node, Node, LEGISLATOR, NUMBER};
pub use action::Action;
pub use ballot_decree_set::BallotDecreeSet;
pub use message_set::MessageSet;

/// The state of the cluster of `ParliamentCluster.tla`: its `VARIABLES` (ParliamentCluster.tla:18).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParliamentCluster {
    /// `nodes` (ParliamentCluster.tla:32).
    nodes: [Node; 3],
    /// `net` (ParliamentCluster.tla:33).
    net: MessageSet,
    /// `votes` (ParliamentCluster.tla:34).
    votes: [[BallotDecreeSet; 2]; 3],
}

impl ParliamentCluster {
    /// `Init` (ParliamentCluster.tla:36): the initial state, the only one `Init` admits.
    #[must_use]
    pub fn init() -> Self {
        Self {
            nodes: LEGISLATOR.map(init_node),
            net: MessageSet::EMPTY,
            votes: LEGISLATOR.map(|_| NUMBER.map(|_| BallotDecreeSet::EMPTY)),
        }
    }

    /// `nodes` (ParliamentCluster.tla:32).
    #[must_use]
    pub fn nodes(&self) -> &[Node; 3] {
        &self.nodes
    }

    /// `net` (ParliamentCluster.tla:33).
    #[must_use]
    pub fn net(&self) -> MessageSet {
        self.net
    }

    /// `votes` (ParliamentCluster.tla:34).
    #[must_use]
    pub fn votes(&self) -> &[[BallotDecreeSet; 2]; 3] {
        &self.votes
    }
}
