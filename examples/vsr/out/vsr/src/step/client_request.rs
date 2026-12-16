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
// Content:    sha256 6988eee9427207513097d357f742e7ed52c33227f7bbaa847e4ffc16385405b3

//! The arm of `step` for the event `ClientRequest`.

use crate::{
    is_primary, narrow, peer, quiet, Int, Message, MessageCase, MessageSeq2, Node, NodeOut, Status,
    MAX_LOG, N,
};

/// From the arm `e.tag = "ClientRequest"` of `Step` (VsrReplica.tla:158).
pub(crate) fn step_client_request(s: Node, e_op: Int) -> NodeOut {
    if (s.status == Status::Normal) && is_primary(s) && (s.log.len() < MAX_LOG) {
        NodeOut {
            node: {
                let mut r = s;
                let old = r.log;
                r.log = old.push(i32::from(e_op));
                r
            },
            out: MessageSeq2::from_fn(N - 1, |t| {
                Message(MessageCase::Prepare {
                    to: narrow(peer(i32::from(s.me), t)),
                    v: s.view,
                    op: e_op,
                    n: narrow(s.log.len() + 1),
                    k: s.commit,
                })
            }),
        }
    } else {
        quiet(s)
    }
}
