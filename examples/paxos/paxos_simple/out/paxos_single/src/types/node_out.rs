// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 07:42:48 UTC
// Generator:  generate-spike 0.0.0 (gen2)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 0f8e3cba64fe, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Command:    gen2 --multiple_out_files --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 91ab0b596fc14235b0d13a78285fd99002232c0af4f189b55f4a4553e7b19390

//! The type `NodeOut`.

use crate::{Message, Node};

/// `NodeOut` (SynodPriest.tla:96).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeOut {
    /// `node` (SynodPriest.tla:96).
    pub(crate) node: Node,
    /// `out` (SynodPriest.tla:96).
    pub(crate) out: Option<Message>,
}

impl NodeOut {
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
