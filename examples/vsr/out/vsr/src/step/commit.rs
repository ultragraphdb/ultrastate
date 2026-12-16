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
// Content:    sha256 d95569b2a82ada068145196d6c3ef0f4c7e0fc45c59a1241191f54912577e12c

//! The arm of `step` for the event `Commit`.

use crate::{is_primary, max, min, narrow, quiet, Int, Node, NodeOut, Status};

/// From the arm `e.tag = "Commit"` of `Step` (VsrReplica.tla:187).
pub(crate) fn step_commit(s: Node, e_v: Int, e_k: Int) -> NodeOut {
    if (s.status == Status::Normal) && (e_v == s.view) && (!is_primary(s)) {
        quiet({
            let mut r = s;
            let old = i32::from(r.commit);
            r.commit = narrow(max(old, min(i32::from(e_k), s.log.len())));
            r
        })
    } else {
        quiet(s)
    }
}
