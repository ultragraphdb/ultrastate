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
// Content:    sha256 8abd056fb0a884a70d72722a68802fdc45a9a9dd650963b9b053cea57e07987f

//! The arm of `step` for the event `Ask`.

use crate::{
    bit, confirm, narrow, other, quiet, Message, MessageCase, MessageSeq2, Node, NodeOut, MAX_READ,
    N,
};

/// From the arm `e.tag = "Ask"` of `Step` (RaftReads.tla:71).
pub(crate) fn step_ask(s: Node) -> NodeOut {
    if (i32::from(s.term) > 0)
        && (i32::from(s.ready) > 0)
        && (s.sent == s.done)
        && (i32::from(s.sent) < MAX_READ)
    {
        NodeOut {
            node: confirm({
                let mut r = s;
                let old = i32::from(r.sent);
                r.sent = narrow(old + 1);
                r.index = s.ready;
                r.answers = bit(i32::from(s.me));
                r
            }),
            out: MessageSeq2::from_fn(N - 1, |i| {
                Message(MessageCase::Check {
                    to: narrow(other(i32::from(s.me), i)),
                    from: s.me,
                    term: s.term,
                    read: narrow(i32::from(s.sent) + 1),
                })
            }),
        }
    } else {
        quiet(s)
    }
}
