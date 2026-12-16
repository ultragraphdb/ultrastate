// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 e4cc7c8805bfeb7b379c05ce245477c67be2862b4417ba81e4c6d3a4b2c30c93

//! The arm of `step` for the event `BeginBallot`.

use crate::{
    at, at_mut, bit_in, narrow, owner, quiet, send, Int, Message, MessageCase, Node, NodeOut, Set,
};

/// From the arm `e.tag = "BeginBallot"` of `Step` (ParliamentLegislator.tla:177).
pub(crate) fn step_begin_ballot(s: Node, e_b: Int, e_q: Set, e_num: Int, e_d: Int) -> NodeOut {
    if bit_in(i32::from(s.me), e_q)
        && (e_b == s.next_bal)
        && (i32::from(e_b) > i32::from(at(&s.prev_bal, i32::from(e_num))))
    {
        send(
            {
                let mut r = s;
                if let Some(slot) = at_mut(&mut r.prev_bal, i32::from(e_num)) {
                    *slot = e_b;
                }
                if let Some(slot) = at_mut(&mut r.prev_dec, i32::from(e_num)) {
                    *slot = e_d;
                }
                r
            },
            Message(MessageCase::Voted {
                to: narrow(owner(i32::from(e_b))),
                b: e_b,
                num: e_num,
                pst: s.me,
            }),
        )
    } else {
        quiet(s)
    }
}
