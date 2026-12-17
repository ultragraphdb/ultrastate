// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 a134febac11e49bfe95141d5951aa001ed6bff82c7c4bbefc206b7299dab61f0

//! The type `NodeOut`.

use crate::{Message, Node};

/// The records of the fields `node` and `out`, which no definition names; `Send` builds the first
/// the generator meets (ElectionNode.tla:39).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeOut {
    /// `node` (ElectionNode.tla:39).
    pub(crate) node: Node,
    /// `out` (ElectionNode.tla:39).
    pub(crate) out: Option<Message>,
}

impl NodeOut {
    /// The record of these field values; never `None`, as every value of each field's type lies in
    /// its set.
    #[must_use]
    pub fn try_new(node: Node, out: Option<Message>) -> Option<Self> {
        Some(Self { node, out })
    }

    /// `node` (ElectionNode.tla:39).
    #[must_use]
    pub fn node(&self) -> Node {
        self.node
    }

    /// `out` (ElectionNode.tla:39).
    #[must_use]
    pub fn out(&self) -> Option<Message> {
        self.out
    }
}
