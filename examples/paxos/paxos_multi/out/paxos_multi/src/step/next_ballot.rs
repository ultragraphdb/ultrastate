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
// Content:    sha256 f1071cc5647dc9e13c0d6e04a76fa550f3894d48e3baad906b63e4b6d50534a7

//! The arm of `step` for the event `NextBallot`.

use crate::{
    known, narrow, owner, quiet, reported, send, Int, Message, MessageCase, Node, NodeOut, NUMBER,
};

/// From the arm `e.tag = "NextBallot"` of `Step` (ParliamentLegislator.tla:132).
pub(crate) fn step_next_ballot(s: Node, e_b: Int, e_n: Int) -> NodeOut {
    if e_b > s.next_bal {
        send(
            {
                let mut r = s;
                r.next_bal = e_b;
                r
            },
            Message(MessageCase::LastVote {
                to: narrow(owner(i32::from(e_b))),
                b: e_b,
                pst: s.me,
                vote: NUMBER.map(|k| reported(s, i32::from(e_n), k)),
                known: NUMBER.map(|k| narrow(known(s, i32::from(e_n), k))),
            }),
        )
    } else {
        quiet(s)
    }
}
