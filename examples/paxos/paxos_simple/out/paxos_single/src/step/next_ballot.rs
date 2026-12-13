// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 07:42:48 UTC
// Generator:  generate-spike 0.0.0 (gen2)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 0f8e3cba64fe, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Command:    gen2 --multiple_out_files --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 453062d79539d58355e72081a94b58cec49a36c69a5c7d89bbcd57760de75947

//! The arm of `step` for the event `NextBallot`.

use crate::{quiet, Int, Node, NodeOut};

/// From the arm `e.tag = "NextBallot"` of `Step` (SynodPriest.tla:112).
pub(crate) fn step_next_ballot(s: Node, e_b: Int) -> NodeOut {
    if e_b >= s.next_bal {
        quiet({
            let mut r = s;
            r.next_bal = e_b;
            r
        })
    } else {
        quiet(s)
    }
}
