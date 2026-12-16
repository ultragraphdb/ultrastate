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
// Content:    sha256 2a40fe0e679eed06a063ee9b08f21a285e455fa5f2e67752debe83937e0a2667

//! The type `NodeOut`.

use crate::{MessageSeq3, Node};

/// `NodeOut` (ParliamentLegislator.tla:79).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeOut {
    /// `node` (ParliamentLegislator.tla:79).
    pub(crate) node: Node,
    /// `out` (ParliamentLegislator.tla:79).
    pub(crate) out: MessageSeq3,
}

impl NodeOut {
    /// The record of these field values; never `None`, as every value of each field's type lies in
    /// its set.
    #[must_use]
    pub fn try_new(node: Node, out: MessageSeq3) -> Option<Self> {
        Some(Self { node, out })
    }

    /// `node` (ParliamentLegislator.tla:79).
    #[must_use]
    pub fn node(&self) -> Node {
        self.node
    }

    /// `out` (ParliamentLegislator.tla:79).
    #[must_use]
    pub fn out(&self) -> MessageSeq3 {
        self.out
    }
}
