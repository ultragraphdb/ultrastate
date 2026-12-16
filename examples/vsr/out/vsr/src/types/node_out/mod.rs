// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 3dabaaf08155a9fc161cfc148bf0ccddc222ad7805d4beb61b3c446779673269

//! The type `NodeOut`.

use crate::{MessageSeq2, Node};

/// `NodeOut` (VsrReplica.tla:88).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeOut {
    /// `node` (VsrReplica.tla:88).
    pub(crate) node: Node,
    /// `out` (VsrReplica.tla:88).
    pub(crate) out: MessageSeq2,
}

impl NodeOut {
    /// The record of these field values; never `None`, as every value of each field's type lies in
    /// its set.
    #[must_use]
    pub fn try_new(node: Node, out: MessageSeq2) -> Option<Self> {
        Some(Self { node, out })
    }

    /// `node` (VsrReplica.tla:88).
    #[must_use]
    pub fn node(&self) -> Node {
        self.node
    }

    /// `out` (VsrReplica.tla:88).
    #[must_use]
    pub fn out(&self) -> MessageSeq2 {
        self.out
    }
}
