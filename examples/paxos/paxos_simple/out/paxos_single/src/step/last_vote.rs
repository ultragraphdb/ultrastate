// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 09:31:36 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 8ea796b6736b, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Command:    gen --multiple_out_files --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 391d46e754f78708a0ec9a686d5708cc18a01700378095d9c074bea79701a9e5

//! The arm of `step` for the event `LastVote`.

use crate::{quiet, Int, Node, NodeOut, Status, VoteSlot};

/// From the arm `e.tag = "LastVote"` of `Step` (SynodPriest.tla:121).
pub(crate) fn step_last_vote(s: Node, e_b: Int, e_pst: Int, e_vbal: Int, e_vdec: Int) -> NodeOut {
    if (s.status == Status::Trying) && (e_b == s.last_tried) {
        quiet({
            let mut r = s;
            if let Some(slot) = usize::try_from(e_pst)
                .ok()
                .and_then(|i| r.prev_votes.get_mut(i))
            {
                *slot = VoteSlot {
                    got: true,
                    bal: e_vbal,
                    dec: e_vdec,
                };
            }
            r
        })
    } else {
        quiet(s)
    }
}
