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
// Content:    sha256 d499486e2965aa46997ae74ec18d4f28790ccf556be8da3dc415dde7813930f3

//! The arm of `step` for the event `SendCommit`.

use crate::{
    is_primary, narrow, peer, quiet, Message, MessageCase, MessageSeq2, Node, NodeOut, Status, N,
};

/// From the arm `e.tag = "SendCommit"` of `Step` (VsrReplica.tla:180).
pub(crate) fn step_send_commit(s: Node) -> NodeOut {
    if (s.status == Status::Normal) && is_primary(s) && (i32::from(s.commit) == s.log.len()) {
        NodeOut {
            node: s,
            out: MessageSeq2::from_fn(N - 1, |t| {
                Message(MessageCase::Commit {
                    to: narrow(peer(i32::from(s.me), t)),
                    v: s.view,
                    k: s.commit,
                })
            }),
        }
    } else {
        quiet(s)
    }
}
