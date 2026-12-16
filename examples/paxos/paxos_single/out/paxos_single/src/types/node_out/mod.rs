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
// Content:    sha256 347fc69eea6199b89f40749dca2b5787b8b5b5e930323cf6b090f2b536346f8c

//! The type `NodeOut`.

use crate::{Message, Node};

/// The records of the fields `node` and `out`, which no definition names; `Quiet` builds the first
/// the generator meets (SynodPriest.tla:96).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeOut {
    /// `node` (SynodPriest.tla:96).
    pub(crate) node: Node,
    /// `out` (SynodPriest.tla:96).
    pub(crate) out: Option<Message>,
}

impl NodeOut {
    /// The record of these field values; never `None`, as every value of each field's type lies in
    /// its set.
    #[must_use]
    pub fn try_new(node: Node, out: Option<Message>) -> Option<Self> {
        Some(Self { node, out })
    }

    /// `node` (SynodPriest.tla:96).
    #[must_use]
    pub fn node(&self) -> Node {
        self.node
    }

    /// `out` (SynodPriest.tla:96).
    #[must_use]
    pub fn out(&self) -> Option<Message> {
        self.out
    }
}
