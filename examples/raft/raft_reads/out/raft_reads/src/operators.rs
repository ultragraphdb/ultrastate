// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 903f0b55dd24f658576fd7909cd2032d9bd212be717c932235b9c1a4942a41c9

//! The operators of RaftReads.tla that `step` and `init_node` call.

use crate::{card, narrow, Message, MessageSeq2, Node, NodeOut, Set, N};

/// From `Quiet` (RaftReads.tla:55).
pub(crate) fn quiet(s: Node) -> NodeOut {
    NodeOut {
        node: s,
        out: MessageSeq2::EMPTY,
    }
}

/// From `IsMajority` (RaftReads.tla:53).
pub(crate) fn is_majority(q: Set) -> bool {
    (2 * card(q)) > N
}

/// From `Confirm` (RaftReads.tla:61).
pub(crate) fn confirm(s: Node) -> Node {
    if is_majority(s.answers) {
        {
            let mut r = s;
            r.done = s.sent;
            r
        }
    } else {
        s
    }
}

/// From `Other` (RaftReads.tla:59).
pub(crate) fn other(p: i32, i: i32) -> i32 {
    if i <= p {
        i - 1
    } else {
        i
    }
}

/// From `Send` (RaftReads.tla:56).
pub(crate) fn send(s: Node, m: Message) -> NodeOut {
    NodeOut {
        node: s,
        out: MessageSeq2::EMPTY.push(m),
    }
}

/// From `InitNode` (RaftReads.tla:50).
#[must_use]
pub fn init_node(p: i32) -> Node {
    Node {
        me: narrow(p),
        term: narrow(0),
        ready: narrow(0),
        sent: narrow(0),
        done: narrow(0),
        index: narrow(0),
        answers: 0,
    }
}
