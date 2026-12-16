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
// Content:    sha256 c6cdf359760376ff4b792e81f1cc3553c5b929687c7b1ff6c1a1e3c4c40da07a

//! Every value of `Status` (SynodPriest.tla:32), and α checked over them.

use paxos_single::Status;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Status`, whose TLA+ set has 3 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Status", Some("Status")), 3, &values());
}

/// Every value of `Status`, in declaration order.
pub(super) fn values() -> Vec<Status> {
    vec![Status::Idle, Status::Trying, Status::Polling]
}
