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
// Content:    sha256 073dd199c41cd37dc66a5ba5740b7dd5e2389f6d7948444714cef19cdcad469d

//! The arm of `step` for the event `SendDoViewChange`.

use crate::{card, d_v_c, quiet, send, Node, NodeOut, Status, F};

/// From the arm `e.tag = "SendDoViewChange"` of `Step` (VsrReplica.tla:204).
pub(crate) fn step_send_do_view_change(s: Node) -> NodeOut {
    if (s.status == Status::ViewChange) && (card(s.svc_from) >= F) {
        send(s, d_v_c(s))
    } else {
        quiet(s)
    }
}
