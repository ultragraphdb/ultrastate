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
// Content:    sha256 35f2f3f925f871689214f35a2c37bcafc0a7eb61435e88bf9117f799fb614d07

//! The arm of `step` for the event `Voted`.

use crate::{
    at, at_mut, bit, narrow, quiet, Int, Message, MessageCase, MessageSeq3, Node, NodeOut, Status,
    N, NO_DECREE,
};

/// From the arm `e.tag = "Voted"` of `Step` (ParliamentLegislator.tla:183).
pub(crate) fn step_voted(s: Node, e_b: Int, e_num: Int, e_pst: Int) -> NodeOut {
    if (s.status == Status::Polling) && (e_b == s.last_tried) {
        let t = {
            let mut r = s;
            if let Some(slot) = at_mut(&mut r.voters, i32::from(e_num)) {
                let old = *slot;
                *slot = old | bit(i32::from(e_pst));
            }
            r
        };
        if (i32::from(at(&t.outcome, i32::from(e_num))) == NO_DECREE)
            && (i32::from(at(&t.decree, i32::from(e_num))) != NO_DECREE)
            && (t.quorum & !at(&t.voters, i32::from(e_num)) == 0)
        {
            NodeOut {
                node: {
                    let mut r = t;
                    if let Some(slot) = at_mut(&mut r.outcome, i32::from(e_num)) {
                        *slot = narrow(i32::from(at(&t.decree, i32::from(e_num))));
                    }
                    r
                },
                out: MessageSeq3::from_fn(N, |k| {
                    Message(MessageCase::Success {
                        to: narrow(k - 1),
                        num: e_num,
                        d: narrow(i32::from(at(&t.decree, i32::from(e_num)))),
                    })
                }),
            }
        } else {
            quiet(t)
        }
    } else {
        quiet(s)
    }
}
