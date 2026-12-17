// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 00b02bcf59e71b601b4a38bfe54ce7ee289a267724fc1ba52638fbb530bdd970

//! The type `NodeOut`.

use crate::{Message, Node};

/// The records of the fields `node` and `out`, which no definition names; `Quiet` builds the first
/// the generator meets (RaftSessions.tla:53).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeOut {
    /// `node` (RaftSessions.tla:53).
    pub(crate) node: Node,
    /// `out` (RaftSessions.tla:53).
    pub(crate) out: Option<Message>,
}

impl NodeOut {
    /// The record of these field values; never `None`, as every value of each field's type lies in
    /// its set.
    #[must_use]
    pub fn try_new(node: Node, out: Option<Message>) -> Option<Self> {
        Some(Self { node, out })
    }

    /// `node` (RaftSessions.tla:53).
    #[must_use]
    pub fn node(&self) -> Node {
        self.node
    }

    /// `out` (RaftSessions.tla:53).
    #[must_use]
    pub fn out(&self) -> Option<Message> {
        self.out
    }
}
