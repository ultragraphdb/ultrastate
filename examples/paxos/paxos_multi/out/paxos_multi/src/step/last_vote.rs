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
// Content:    sha256 77451637df6092fc796986b6d363fdb0b8354fd8491826834385c440f5bb518c

//! The arm of `step` for the event `LastVote`.

use crate::{
    at, bit, is_majority, narrow, quiet, Int, Node, NodeOut, Status, Vote, NO_DECREE, NUMBER,
};

/// From the arm `e.tag = "LastVote"` of `Step` (ParliamentLegislator.tla:141).
pub(crate) fn step_last_vote(
    s: Node,
    e_b: Int,
    e_pst: Int,
    e_vote: [Vote; 2],
    e_known: [Int; 2],
) -> NodeOut {
    if (s.status == Status::Trying) && (e_b == s.last_tried) {
        let t = {
            let mut r = s;
            let old = r.senders;
            r.senders = old | bit(i32::from(e_pst));
            r.max_vote = NUMBER.map(|k| {
                if i32::from(at(&e_vote, k).bal) > i32::from(at(&s.max_vote, k).bal) {
                    at(&e_vote, k)
                } else {
                    at(&s.max_vote, k)
                }
            });
            r.outcome = NUMBER.map(|k| {
                narrow(if i32::from(at(&s.outcome, k)) == NO_DECREE {
                    i32::from(at(&e_known, k))
                } else {
                    i32::from(at(&s.outcome, k))
                })
            });
            r
        };
        if is_majority(t.senders) {
            quiet({
                let mut r = t;
                r.status = Status::Polling;
                r.quorum = t.senders;
                r
            })
        } else {
            quiet(t)
        }
    } else {
        quiet(s)
    }
}
