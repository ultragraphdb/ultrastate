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
// Content:    sha256 96aa4cbae96a60948664726d50fe9e375770b9328ae4f0e93da778daa0c2850f

//! The arm of `step` for the event `Recovery`.

use crate::{
    is_primary, narrow, quiet, send, Int, IntSeq1, Message, MessageCase, Node, NodeOut, Status,
    NO_COMMIT,
};

/// From the arm `e.tag = "Recovery"` of `Step` (VsrReplica.tla:254).
pub(crate) fn step_recovery(s: Node, e_i: Int, e_x: Int) -> NodeOut {
    let is_primary_value = is_primary(s);
    if s.status == Status::Normal {
        send(
            s,
            Message(MessageCase::RecoveryResponse {
                to: e_i,
                v: s.view,
                x: e_x,
                l: if is_primary_value {
                    s.log
                } else {
                    IntSeq1::EMPTY
                },
                k: narrow(if is_primary_value {
                    i32::from(s.commit)
                } else {
                    NO_COMMIT
                }),
                j: s.me,
            }),
        )
    } else {
        quiet(s)
    }
}
