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
// Content:    sha256 846b712fae45584008d434feeb89640329a22839d5b1491299eef8654e6e6968

//! The arm of `step` for the event `StartViewChange`.

use crate::{active, bit, join, quiet, Int, Node, NodeOut, Status};

/// From the arm `e.tag = "StartViewChange"` of `Step` (VsrReplica.tla:197).
pub(crate) fn step_start_view_change(s: Node, e_v: Int, e_i: Int) -> NodeOut {
    let quiet_value = quiet(s);
    if (!active(s)) || (e_v < s.view) {
        quiet_value
    } else {
        if e_v > s.view {
            join(s, i32::from(e_v), bit(i32::from(e_i)))
        } else {
            if s.status == Status::ViewChange {
                quiet({
                    let mut r = s;
                    let old = r.svc_from;
                    r.svc_from = old | bit(i32::from(e_i));
                    r
                })
            } else {
                quiet_value
            }
        }
    }
}
