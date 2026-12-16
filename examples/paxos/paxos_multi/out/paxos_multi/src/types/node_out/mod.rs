// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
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
