// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 19626c5e1f549eb70ad0a6dba1df6fcb1804b9cd19269d8b5027012dc0d45346

//! Every value of `LocalEvent` (SynodPriest.tla:54), and α checked over them.

use paxos_single::LocalEvent;
use ultrastate_tla::Oracle;

use super::combine::subsets;
use crate::AlphaCheck;

/// Checks α over every value of `LocalEvent`, whose TLA+ set has 31 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("LocalEvent", Some("LocalEvent")), 31, &values());
}

/// Every value of `LocalEvent`, variant by variant in declaration order.
pub(super) fn values() -> Vec<LocalEvent> {
    let mut all = Vec::new();
    try_new_ballot_values(&mut all);
    send_next_ballot_values(&mut all);
    send_begin_ballot_values(&mut all);
    send_success_values(&mut all);
    start_polling_values(&mut all);
    send_last_vote_values(&mut all);
    send_voted_values(&mut all);
    succeed_values(&mut all);
    forget_values(&mut all);
    all
}

/// The values of `LocalEvent` tagged `TryNewBallot`.
fn try_new_ballot_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=3 {
        all.extend(LocalEvent::try_new_ballot(x0));
    }
}

/// The values of `LocalEvent` tagged `SendNextBallot`.
fn send_next_ballot_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=3 {
        all.extend(LocalEvent::send_next_ballot(x0));
    }
}

/// The values of `LocalEvent` tagged `SendBeginBallot`.
fn send_begin_ballot_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=3 {
        all.extend(LocalEvent::send_begin_ballot(x0));
    }
}

/// The values of `LocalEvent` tagged `SendSuccess`.
fn send_success_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=3 {
        all.extend(LocalEvent::send_success(x0));
    }
}

/// The values of `LocalEvent` tagged `StartPolling`.
fn start_polling_values(all: &mut Vec<LocalEvent>) {
    for x0 in subsets(0..=2) {
        for x1 in -2..=3 {
            all.extend(LocalEvent::start_polling(x0, x1));
        }
    }
}

/// The values of `LocalEvent` tagged `SendLastVote`.
fn send_last_vote_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::send_last_vote());
}

/// The values of `LocalEvent` tagged `SendVoted`.
fn send_voted_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::send_voted());
}

/// The values of `LocalEvent` tagged `Succeed`.
fn succeed_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::succeed());
}

/// The values of `LocalEvent` tagged `Forget`.
fn forget_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::forget());
}
