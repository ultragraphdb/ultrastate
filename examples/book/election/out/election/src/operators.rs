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
// Content:    sha256 ab9fc98495de0457494eda00be9572d52a2c127a89741b6690b532cef90bffe3

//! The operators of ElectionNode.tla that `step` and `init_node` call.

use crate::{card, narrow, Message, Node, NodeOut, Set, N, NO_VOTE};

/// From `Send` (ElectionNode.tla:39).
pub(crate) fn send(s: Node, m: Message) -> NodeOut {
    NodeOut {
        node: s,
        out: Some(m),
    }
}

/// From `Quiet` (ElectionNode.tla:38).
pub(crate) fn quiet(s: Node) -> NodeOut {
    NodeOut { node: s, out: None }
}

/// From `IsMajority` (ElectionNode.tla:36).
pub(crate) fn is_majority(q: Set) -> bool {
    (2 * card(q)) > N
}

/// From `InitNode` (ElectionNode.tla:34).
#[must_use]
pub fn init_node(p: i32) -> Node {
    Node {
        me: narrow(p),
        vote: narrow(NO_VOTE),
        backers: 0,
        leader: false,
    }
}
