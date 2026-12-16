// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 323b4217d5aa66a4875404a6a73844f7a78857f40dc437c8f541ec2ac4f589bb

//! Every value of `LocalEvent` (ParliamentLegislator.tla:71), and α checked over them.

use paxos_multi::LocalEvent;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `LocalEvent`, whose TLA+ set has 7 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("LocalEvent", Some("LocalEvent")), 7, &values());
}

/// Every value of `LocalEvent`, variant by variant in declaration order.
pub(super) fn values() -> Vec<LocalEvent> {
    let mut all = Vec::new();
    try_new_ballot_values(&mut all);
    propose_values(&mut all);
    forget_values(&mut all);
    all
}

/// The values of `LocalEvent` tagged `TryNewBallot`.
fn try_new_ballot_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=3 {
        all.extend(LocalEvent::try_new_ballot(x0));
    }
}

/// The values of `LocalEvent` tagged `Propose`.
fn propose_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(LocalEvent::propose(x0, x1));
        }
    }
}

/// The values of `LocalEvent` tagged `Forget`.
fn forget_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::forget());
}
