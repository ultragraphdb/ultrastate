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
// Content:    sha256 6843ea6cc6579506d62b0d6849e00a51f43f53832745de90b5d07b4838a317f1

//! The arm of `step` for the event `DoViewChange`.

use crate::{
    active, bit, bit_in, card, max, narrow, primary, quiet, s_v_cs_message_seq2, settled,
    start_views_message_seq2, Int, IntSeq1, Node, NodeOut, Status, F,
};

/// From the arm `e.tag = "DoViewChange"` of `Step` (VsrReplica.tla:208).
pub(crate) fn step_do_view_change(
    s: Node,
    e_v: Int,
    e_l: IntSeq1,
    e_vn: Int,
    e_k: Int,
    e_i: Int,
) -> NodeOut {
    let settled_value = settled(s);
    if ((!active(s)) || (primary(i32::from(e_v)) != i32::from(s.me)) || (e_v < s.view))
        || ((e_v == s.view)
            && ((s.status != Status::ViewChange) || bit_in(i32::from(e_i), s.dvc_from)))
    {
        quiet(s)
    } else {
        if e_v > s.view {
            NodeOut {
                node: {
                    let mut r = settled_value;
                    r.view = e_v;
                    r.status = Status::ViewChange;
                    r.dvc_from = bit(i32::from(e_i));
                    r.dvc_log = e_l;
                    r.dvc_normal = e_vn;
                    r.dvc_commit = e_k;
                    r
                },
                out: s_v_cs_message_seq2(i32::from(s.me), i32::from(e_v)),
            }
        } else {
            let from = s.dvc_from | bit(i32::from(e_i));
            let newer =
                (e_vn > s.dvc_normal) || ((e_vn == s.dvc_normal) && (e_l.len() > s.dvc_log.len()));
            let l = if newer { e_l } else { s.dvc_log };
            let k = max(i32::from(s.dvc_commit), i32::from(e_k));
            if (card(from) >= (F + 1)) && bit_in(i32::from(s.me), from) {
                NodeOut {
                    node: {
                        let mut r = settled_value;
                        r.status = Status::Normal;
                        r.log = l;
                        r.commit = narrow(k);
                        r.last_normal = s.view;
                        r
                    },
                    out: start_views_message_seq2(i32::from(s.me), i32::from(s.view), l, k),
                }
            } else {
                quiet({
                    let mut r = s;
                    r.dvc_from = from;
                    r.dvc_log = l;
                    r.dvc_normal = narrow(if newer {
                        i32::from(e_vn)
                    } else {
                        i32::from(s.dvc_normal)
                    });
                    r.dvc_commit = narrow(k);
                    r
                })
            }
        }
    }
}
