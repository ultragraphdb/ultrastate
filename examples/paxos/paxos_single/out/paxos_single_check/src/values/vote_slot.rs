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
// Content:    sha256 64cb26e0992176d520b591f4f537701e0af5a0683143200e1e993b435554503b

//! Every value of `VoteSlot` (SynodPriest.tla:36), and α checked over them.

use paxos_single::VoteSlot;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `VoteSlot`, whose TLA+ set has 10 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("VoteSlot", Some("VoteSlot")), 10, &values());
}

/// Every value of `VoteSlot`: those `try_new` accepts among the combinations of candidate field
/// values, each field's values with every integer of the model and one beyond either end for an
/// integer and both Booleans for a Boolean.
pub(super) fn values() -> Vec<VoteSlot> {
    let mut all = Vec::new();
    for x0 in [false, true] {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                all.extend(VoteSlot::try_new(x0, x1, x2));
            }
        }
    }
    all
}
