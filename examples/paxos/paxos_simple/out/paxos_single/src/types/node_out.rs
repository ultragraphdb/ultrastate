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
