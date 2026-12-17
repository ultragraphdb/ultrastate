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
// Content:    sha256 37e368f0b4e64a983cca8aa2a1a13ffaefa15bf06d82f5c6adc7d523dca40656

//! The operators of RaftSessions.tla that `step` and `init_node` call.

use crate::{narrow, Message, Node, NodeOut, CLIENT};

/// From `Quiet` (RaftSessions.tla:53).
pub(crate) fn quiet(s: Node) -> NodeOut {
    NodeOut { node: s, out: None }
}

/// From `Send` (RaftSessions.tla:54).
pub(crate) fn send(s: Node, m: Message) -> NodeOut {
    NodeOut {
        node: s,
        out: Some(m),
    }
}

/// From `InitNode` (RaftSessions.tla:51).
#[must_use]
pub fn init_node(p: i32) -> Node {
    Node {
        me: narrow(p),
        at: narrow(0),
        last: CLIENT.map(|_| narrow(0)),
        run: false,
    }
}
