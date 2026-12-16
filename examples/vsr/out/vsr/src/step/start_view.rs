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
// Content:    sha256 db1d38f3928e708afce0e41d43e939c37e7eebf42a98c6666d58b4f62bc0ca36

//! The arm of `step` for the event `StartView`.

use crate::{
    active, max, narrow, primary, quiet, send, settled, Int, IntSeq1, Message, MessageCase, Node,
    NodeOut, Status,
};

/// From the arm `e.tag = "StartView"` of `Step` (VsrReplica.tla:233).
pub(crate) fn step_start_view(s: Node, e_v: Int, e_l: IntSeq1, e_k: Int) -> NodeOut {
    let settled_value = settled(s);
    if active(s) && ((e_v > s.view) || ((e_v == s.view) && (s.status == Status::ViewChange))) {
        let k = max(i32::from(s.commit), i32::from(e_k));
        if e_l.len() > k {
            send(
                {
                    let mut r = settled_value;
                    r.view = e_v;
                    r.status = Status::Normal;
                    r.log = e_l;
                    r.commit = narrow(k);
                    r.last_normal = e_v;
                    r
                },
                Message(MessageCase::PrepareOk {
                    to: narrow(primary(i32::from(e_v))),
                    v: e_v,
                    n: narrow(e_l.len()),
                    i: s.me,
                }),
            )
        } else {
            quiet({
                let mut r = settled_value;
                r.view = e_v;
                r.status = Status::Normal;
                r.log = e_l;
                r.commit = narrow(k);
                r.last_normal = e_v;
                r
            })
        }
    } else {
        quiet(s)
    }
}
