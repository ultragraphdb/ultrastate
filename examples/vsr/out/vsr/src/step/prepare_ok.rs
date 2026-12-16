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
// Content:    sha256 b9fcfbac0789f1cba7ee65e8444f614448b1710d365658c05610add7df654508

//! The arm of `step` for the event `PrepareOk`.

use crate::{at_mut, commit_point, is_primary, max, narrow, quiet, Int, Node, NodeOut, Status};

/// From the arm `e.tag = "PrepareOk"` of `Step` (VsrReplica.tla:173).
pub(crate) fn step_prepare_ok(s: Node, e_v: Int, e_n: Int, e_i: Int) -> NodeOut {
    if ((s.status == Status::Normal) && (e_v == s.view) && is_primary(s))
        && (i32::from(e_n) <= s.log.len())
    {
        let a = {
            let mut r = s.acked;
            if let Some(slot) = at_mut(&mut r, i32::from(e_i)) {
                let old = i32::from(*slot);
                *slot = narrow(max(old, i32::from(e_n)));
            }
            r
        };
        quiet({
            let mut r = s;
            r.acked = a;
            let old = i32::from(r.commit);
            r.commit = narrow(max(old, commit_point(i32::from(s.me), a, s.log.len())));
            r
        })
    } else {
        quiet(s)
    }
}
