// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 16331f98d98a4286d655f3179648444de64c70ac5e68cdd71774488c73ab5828

//! The type `NodeOut`.

use crate::{Message, Node};

/// The records of the fields `node` and `out`, which no definition names; `Quiet` builds the first
/// the generator meets (RaftTransfer.tla:52).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeOut {
    /// `node` (RaftTransfer.tla:52).
    pub(crate) node: Node,
    /// `out` (RaftTransfer.tla:52).
    pub(crate) out: Option<Message>,
}

impl NodeOut {
    /// The record of these field values; never `None`, as every value of each field's type lies in
    /// its set.
    #[must_use]
    pub fn try_new(node: Node, out: Option<Message>) -> Option<Self> {
        Some(Self { node, out })
    }

    /// `node` (RaftTransfer.tla:52).
    #[must_use]
    pub fn node(&self) -> Node {
        self.node
    }

    /// `out` (RaftTransfer.tla:52).
    #[must_use]
    pub fn out(&self) -> Option<Message> {
        self.out
    }
}
