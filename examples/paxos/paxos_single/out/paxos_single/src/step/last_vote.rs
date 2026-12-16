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
// Content:    sha256 238a3264fe9e5d45eafd63c4b3136c5a0c22a73f903c1fa813e4e438807cebc8

//! The arm of `step` for the event `LastVote`.

use crate::{at_mut, quiet, Int, Node, NodeOut, Status, VoteSlot};

/// From the arm `e.tag = "LastVote"` of `Step` (SynodPriest.tla:121).
pub(crate) fn step_last_vote(s: Node, e_b: Int, e_pst: Int, e_vbal: Int, e_vdec: Int) -> NodeOut {
    if (s.status == Status::Trying) && (e_b == s.last_tried) {
        quiet({
            let mut r = s;
            if let Some(slot) = at_mut(&mut r.prev_votes, i32::from(e_pst)) {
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
