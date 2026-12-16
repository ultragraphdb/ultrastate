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
// Content:    sha256 2502520f9eb30a80e85e431f5d3de126dabd4f4c6adc4f2f25a4ebf5e9c88a4c

//! The arm of `step` for the event `RecoveryResponse`.

use crate::{
    bit, card, narrow, quiet, settled, Int, IntSeq1, Node, NodeOut, Status, F, NO_COMMIT, NO_VIEW,
};

/// From the arm `e.tag = "RecoveryResponse"` of `Step` (VsrReplica.tla:262).
pub(crate) fn step_recovery_response(
    s: Node,
    e_v: Int,
    e_x: Int,
    e_l: IntSeq1,
    e_k: Int,
    e_j: Int,
) -> NodeOut {
    if (s.status == Status::Recovering) && (e_x == s.nonce) && (e_v >= s.view) {
        let from = s.rec_from | bit(i32::from(e_j));
        let later = e_v > s.rec_view;
        let from_primary = (e_v >= s.rec_view) && (i32::from(e_k) != NO_COMMIT);
        let w = if later {
            i32::from(e_v)
        } else {
            i32::from(s.rec_view)
        };
        let l = if from_primary {
            e_l
        } else {
            if later {
                IntSeq1::EMPTY
            } else {
                s.rec_log
            }
        };
        let k = if from_primary {
            i32::from(e_k)
        } else {
            if later {
                NO_COMMIT
            } else {
                i32::from(s.rec_commit)
            }
        };
        if (card(from) >= (F + 1)) && (w != NO_VIEW) && (k != NO_COMMIT) {
            quiet({
                let mut r = settled(s);
                r.status = Status::Normal;
                r.view = narrow(w);
                r.log = l;
                r.commit = narrow(k);
                r.last_normal = narrow(w);
                r
            })
        } else {
            quiet({
                let mut r = s;
                r.rec_from = from;
                r.rec_view = narrow(w);
                r.rec_log = l;
                r.rec_commit = narrow(k);
                r
            })
        }
    } else {
        quiet(s)
    }
}
