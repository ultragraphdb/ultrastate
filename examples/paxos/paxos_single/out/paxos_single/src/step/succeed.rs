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
// Content:    sha256 438f2bc9f1cc021ac0bca58a41cd4935d9022b378010cc090d8dfd18d9f9e240

//! The arm of `step` for the event `Succeed`.

use crate::{quiet, Node, NodeOut, Status, NO_DECREE};

/// From the arm `e.tag = "Succeed"` of `Step` (SynodPriest.tla:154).
pub(crate) fn step_succeed(s: Node) -> NodeOut {
    if ((s.status == Status::Polling) && (i32::from(s.outcome) == NO_DECREE))
        && ((s.quorum & !s.voters == 0) && (i32::from(s.decree) != NO_DECREE))
    {
        quiet({
            let mut r = s;
            r.outcome = s.decree;
            r
        })
    } else {
        quiet(s)
    }
}
