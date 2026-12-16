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
// Content:    sha256 a2b3ae03ac8a731ca7542e25287ceb11768fb03a76fe2d11350988df8afd50ad

//! The arm of `step` for the event `Voted`.

use crate::{bit, quiet, Int, Node, NodeOut, Status};

/// From the arm `e.tag = "Voted"` of `Step` (SynodPriest.tla:150).
pub(crate) fn step_voted(s: Node, e_b: Int, e_pst: Int) -> NodeOut {
    if (s.status == Status::Polling) && (e_b == s.last_tried) {
        quiet({
            let mut r = s;
            let old = r.voters;
            r.voters = old | bit(i32::from(e_pst));
            r
        })
    } else {
        quiet(s)
    }
}
