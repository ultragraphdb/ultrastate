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
// Content:    sha256 446a5817d72618db5768cd1321c8076373ea92b454cadf741006f960268fb70d

//! The arm of `step` for the event `BeginBallot`.

use crate::{quiet, Int, Node, NodeOut};

/// From the arm `e.tag = "BeginBallot"` of `Step` (SynodPriest.tla:141).
pub(crate) fn step_begin_ballot(s: Node, e_b: Int, e_d: Int) -> NodeOut {
    if (e_b == s.next_bal) && (e_b > s.prev_bal) {
        quiet({
            let mut r = s;
            r.prev_bal = e_b;
            r.prev_dec = e_d;
            r
        })
    } else {
        quiet(s)
    }
}
