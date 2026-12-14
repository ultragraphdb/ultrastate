// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 11:22:07 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 607914a273f0, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 c4b098eb0e5aae4d28b52a756fca11de0b18d49974b5dbacbf7ccd875ea08cc3

//! Every value of `BallotDecreeSet` (SynodCluster.tla:24), and α checked over them.

use paxos_single::BallotDecreeSet;
use ultrastate_tla::Oracle;

use super::combine::sets;
use crate::AlphaCheck;

/// Checks α over every value of `BallotDecreeSet`, whose type has 16 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("BallotDecreeSet", None), 16, &values());
}

/// Every value of `BallotDecreeSet`: each set `try_from_elements` builds of a subset of its
/// elements and of a tuple outside them.
pub(super) fn values() -> Vec<BallotDecreeSet> {
    let mut elements = Vec::new();
    for x0 in 0..=1 {
        for x1 in 0..=1 {
            elements.push((x0, x1));
        }
    }
    elements.push((-1, 0));
    sets(&elements, BallotDecreeSet::try_from_elements)
}
