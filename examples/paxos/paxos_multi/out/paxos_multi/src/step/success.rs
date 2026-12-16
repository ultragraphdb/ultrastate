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
// Content:    sha256 af41d716eeca4a060b2c844e4d9e93162a2f6b946be60f6c9adfbcce6dbb86ae

//! The arm of `step` for the event `Success`.

use crate::{at, at_mut, quiet, Int, Node, NodeOut, NO_DECREE};

/// From the arm `e.tag = "Success"` of `Step` (ParliamentLegislator.tla:196).
pub(crate) fn step_success(s: Node, e_num: Int, e_d: Int) -> NodeOut {
    if i32::from(at(&s.outcome, i32::from(e_num))) == NO_DECREE {
        quiet({
            let mut r = s;
            if let Some(slot) = at_mut(&mut r.outcome, i32::from(e_num)) {
                *slot = e_d;
            }
            r
        })
    } else {
        quiet(s)
    }
}
