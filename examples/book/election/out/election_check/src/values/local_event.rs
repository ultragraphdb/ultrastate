// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 fbb7476e0cd6c5b5b63eca57ef5d09aeb82983b369e6748e030eb88f0dcee420

//! Every value of `LocalEvent` (ElectionNode.tla:31), and α checked over them.

use election::LocalEvent;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `LocalEvent`, whose TLA+ set has 5 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("LocalEvent", Some("LocalEvent")), 5, &values());
}

/// Every value of `LocalEvent`, variant by variant in declaration order.
pub(super) fn values() -> Vec<LocalEvent> {
    let mut all = Vec::new();
    campaign_values(&mut all);
    win_values(&mut all);
    crash_values(&mut all);
    all
}

/// The values of `LocalEvent` tagged `Campaign`.
fn campaign_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=3 {
        all.extend(LocalEvent::campaign(x0));
    }
}

/// The values of `LocalEvent` tagged `Win`.
fn win_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::win());
}

/// The values of `LocalEvent` tagged `Crash`.
fn crash_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::crash());
}
