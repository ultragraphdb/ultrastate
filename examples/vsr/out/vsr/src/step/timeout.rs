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
// Content:    sha256 40991f43e3a41a66c0c9a25ed5010444ba92f1d7bd9de181fb4139b7a0139313

//! The arm of `step` for the event `Timeout`.

use crate::{active, is_primary, join, quiet, Node, NodeOut, Status, MAX_VIEW};

/// From the arm `e.tag = "Timeout"` of `Step` (VsrReplica.tla:191).
pub(crate) fn step_timeout(s: Node) -> NodeOut {
    if active(s)
        && (i32::from(s.view) < MAX_VIEW)
        && ((s.status == Status::ViewChange) || (!is_primary(s)))
    {
        join(s, i32::from(s.view) + 1, 0)
    } else {
        quiet(s)
    }
}
