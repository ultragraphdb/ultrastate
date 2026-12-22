// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 5a5735b216e3777fb86c51325174d5cc598728770a39d14d0960c8af3129277f

//! The type `NodeOut`.

use crate::{MessageSeq2, Node};

/// `NodeOut` (RaftServer.tla:64).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeOut {
    /// `node` (RaftServer.tla:64).
    pub(crate) node: Node,
    /// `out` (RaftServer.tla:64).
    pub(crate) out: MessageSeq2,
}

impl NodeOut {
    /// The record of these field values; never `None`, as every value of each field's type lies in
    /// its set.
    #[must_use]
    pub fn try_new(node: Node, out: MessageSeq2) -> Option<Self> {
        Some(Self { node, out })
    }

    /// `node` (RaftServer.tla:64).
    #[must_use]
    pub fn node(&self) -> Node {
        self.node
    }

    /// `out` (RaftServer.tla:64).
    #[must_use]
    pub fn out(&self) -> MessageSeq2 {
        self.out
    }
}
