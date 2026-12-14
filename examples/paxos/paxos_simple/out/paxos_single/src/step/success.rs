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
// Content:    sha256 41da1d51c8f5bb5dd6512f9b65e604d501247e28ade499ff0604b45ee4b6fd14

//! The arm of `step` for the event `Success`.

use crate::{quiet, Int, Node, NodeOut, NO_DECREE};

/// From the arm `e.tag = "Success"` of `Step` (SynodPriest.tla:163).
pub(crate) fn step_success(s: Node, e_d: Int) -> NodeOut {
    if i32::from(s.outcome) == NO_DECREE {
        quiet({
            let mut r = s;
            r.outcome = e_d;
            r
        })
    } else {
        quiet(s)
    }
}
