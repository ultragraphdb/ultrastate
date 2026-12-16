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
// Content:    sha256 40e65e04cc9438c9baa430a66c04f322dcf3d6ff0c3c970f5fcdc303bf1c9f8d

//! The arm of `step` for the event `Prepare`.

use crate::{
    is_primary, max, min, narrow, primary, quiet, send, Int, Message, MessageCase, Node, NodeOut,
    Status,
};

/// From the arm `e.tag = "Prepare"` of `Step` (VsrReplica.tla:165).
pub(crate) fn step_prepare(s: Node, e_v: Int, e_op: Int, e_n: Int, e_k: Int) -> NodeOut {
    if ((s.status == Status::Normal) && (e_v == s.view) && (!is_primary(s)))
        && (i32::from(e_n) == (s.log.len() + 1))
    {
        send(
            {
                let mut r = s;
                let old = r.log;
                r.log = old.push(i32::from(e_op));
                let old_2 = i32::from(r.commit);
                r.commit = narrow(max(old_2, min(i32::from(e_k), i32::from(e_n))));
                r
            },
            Message(MessageCase::PrepareOk {
                to: narrow(primary(i32::from(s.view))),
                v: s.view,
                n: e_n,
                i: s.me,
            }),
        )
    } else {
        quiet(s)
    }
}
