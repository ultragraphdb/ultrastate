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
// Content:    sha256 041f48e403cbcf7474b22a50f5b0a63b23368bc36e066dad9ff1402c7e02676c

//! The arm of `step` for the event `Crash`.

use crate::{
    narrow, peer, quiet, settled, IntSeq1, Message, MessageCase, MessageSeq2, Node, NodeOut,
    Status, FIRST_FAULTY, LAST_FAULTY, MAX_NONCE, N,
};

/// From the arm `e.tag = "Crash"` of `Step` (VsrReplica.tla:244).
pub(crate) fn step_crash(s: Node) -> NodeOut {
    if (i32::from(s.nonce) < MAX_NONCE)
        && (FIRST_FAULTY <= i32::from(s.me))
        && (i32::from(s.me) <= LAST_FAULTY)
    {
        NodeOut {
            node: {
                let mut r = settled(s);
                let old = i32::from(r.nonce);
                r.nonce = narrow(old + 1);
                let old_2 = i32::from(r.view);
                r.view = narrow(old_2);
                r.status = Status::Recovering;
                r.log = IntSeq1::EMPTY;
                r.commit = narrow(0);
                r.last_normal = narrow(0);
                r
            },
            out: MessageSeq2::from_fn(N - 1, |t| {
                Message(MessageCase::Recovery {
                    to: narrow(peer(i32::from(s.me), t)),
                    i: s.me,
                    x: narrow(i32::from(s.nonce) + 1),
                })
            }),
        }
    } else {
        quiet(s)
    }
}
