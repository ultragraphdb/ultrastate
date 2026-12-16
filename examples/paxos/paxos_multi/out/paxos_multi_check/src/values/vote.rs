// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:54:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 f1b297c094aae60faa23cc7ba2b18033f166e6b0fd63e805ba15fbd2d2ba6aad
// Commit:     d7e03d915223 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 a874bb90805bfd2e03e8334fc7255ddcaec5df9cb8c3327ea72d6acb5ceaa06a

//! Every value of `Vote` (ParliamentLegislator.tla:47), and α checked over them.

use paxos_multi::Vote;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Vote`, whose TLA+ set has 9 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Vote", Some("Vote")), 9, &values());
}

/// Every value of `Vote`: those `try_new` accepts among the combinations of candidate field values,
/// each field's values with every integer of the model and one beyond either end for an integer and
/// both Booleans for a Boolean.
pub(super) fn values() -> Vec<Vote> {
    let mut all = Vec::new();
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Vote::try_new(x0, x1));
        }
    }
    all
}
