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
// Content:    sha256 c01eb4031af37dfe2ca34b69d4c011ede8faa4e96f1048d70050e402a97f44ad

//! Every value of `Event` (RaftTransfer.tla:48), and α checked over them.

use raft_transfer::Event;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Event`, whose TLA+ set has 18 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Event", Some("Event")), 18, &values());
}

/// Every value of `Event`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Event> {
    let mut all = Vec::new();
    raft_values(&mut all);
    transfer_values(&mut all);
    holds_values(&mut all);
    abort_values(&mut all);
    restart_values(&mut all);
    timeout_now_values(&mut all);
    all
}

/// The values of `Event` tagged `Raft`.
fn raft_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in [false, true] {
            all.extend(Event::raft(x0, x1));
        }
    }
}

/// The values of `Event` tagged `Transfer`.
fn transfer_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        all.extend(Event::transfer(x0));
    }
}

/// The values of `Event` tagged `Holds`.
fn holds_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        all.extend(Event::holds(x0));
    }
}

/// The values of `Event` tagged `Abort`.
fn abort_values(all: &mut Vec<Event>) {
    all.push(Event::abort());
}

/// The values of `Event` tagged `Restart`.
fn restart_values(all: &mut Vec<Event>) {
    all.push(Event::restart());
}

/// The values of `Event` tagged `TimeoutNow`.
fn timeout_now_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Event::timeout_now(x0, x1));
        }
    }
}
