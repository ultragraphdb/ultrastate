// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 8390ac77a0baa57680c50f45b2b904530e59877e940bf3a9613bf1405d5b92ba

//! Every value of `LocalEvent` (RaftTransfer.tla:45), and α checked over them.

use raft_transfer::LocalEvent;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `LocalEvent`, whose TLA+ set has 12 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("LocalEvent", Some("LocalEvent")), 12, &values());
}

/// Every value of `LocalEvent`, variant by variant in declaration order.
pub(super) fn values() -> Vec<LocalEvent> {
    let mut all = Vec::new();
    raft_values(&mut all);
    transfer_values(&mut all);
    holds_values(&mut all);
    abort_values(&mut all);
    restart_values(&mut all);
    all
}

/// The values of `LocalEvent` tagged `Raft`.
fn raft_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=3 {
        for x1 in [false, true] {
            all.extend(LocalEvent::raft(x0, x1));
        }
    }
}

/// The values of `LocalEvent` tagged `Transfer`.
fn transfer_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=3 {
        all.extend(LocalEvent::transfer(x0));
    }
}

/// The values of `LocalEvent` tagged `Holds`.
fn holds_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=3 {
        all.extend(LocalEvent::holds(x0));
    }
}

/// The values of `LocalEvent` tagged `Abort`.
fn abort_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::abort());
}

/// The values of `LocalEvent` tagged `Restart`.
fn restart_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::restart());
}
