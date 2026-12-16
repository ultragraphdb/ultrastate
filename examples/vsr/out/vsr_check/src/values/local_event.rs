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
// Content:    sha256 03620cabe16d09c476d24e4c7dd3489235bcfb95afdeebe6267dfcd15c070c6f

//! Every value of `LocalEvent` (VsrReplica.tla:82), and α checked over them.

use ultrastate_tla::Oracle;
use vsr::LocalEvent;

use crate::AlphaCheck;

/// Checks α over every value of `LocalEvent`, whose TLA+ set has 6 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("LocalEvent", Some("LocalEvent")), 6, &values());
}

/// Every value of `LocalEvent`, variant by variant in declaration order.
pub(super) fn values() -> Vec<LocalEvent> {
    let mut all = Vec::new();
    client_request_values(&mut all);
    timeout_values(&mut all);
    send_commit_values(&mut all);
    send_do_view_change_values(&mut all);
    crash_values(&mut all);
    all
}

/// The values of `LocalEvent` tagged `ClientRequest`.
fn client_request_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=3 {
        all.extend(LocalEvent::client_request(x0));
    }
}

/// The values of `LocalEvent` tagged `Timeout`.
fn timeout_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::timeout());
}

/// The values of `LocalEvent` tagged `SendCommit`.
fn send_commit_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::send_commit());
}

/// The values of `LocalEvent` tagged `SendDoViewChange`.
fn send_do_view_change_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::send_do_view_change());
}

/// The values of `LocalEvent` tagged `Crash`.
fn crash_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::crash());
}
