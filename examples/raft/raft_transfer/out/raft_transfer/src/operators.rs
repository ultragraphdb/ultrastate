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
// Content:    sha256 acf19e7642f71a6af0823455b49fd9edbc8da7030ef0bd55f80498605460abd7

//! The operators of RaftTransfer.tla that `step` and `init_node` call.

use crate::{narrow, Message, Node, NodeOut, NIL};

/// From `Quiet` (RaftTransfer.tla:52).
pub(crate) fn quiet(s: Node) -> NodeOut {
    NodeOut { node: s, out: None }
}

/// From `Send` (RaftTransfer.tla:53).
pub(crate) fn send(s: Node, m: Message) -> NodeOut {
    NodeOut {
        node: s,
        out: Some(m),
    }
}

/// From `InitNode` (RaftTransfer.tla:50).
#[must_use]
pub fn init_node(p: i32) -> Node {
    Node {
        me: narrow(p),
        term: narrow(0),
        leads: false,
        target: narrow(NIL),
        stand: false,
    }
}
