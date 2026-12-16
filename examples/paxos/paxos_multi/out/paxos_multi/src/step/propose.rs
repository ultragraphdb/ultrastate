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
// Content:    sha256 cd6c7999339a3dae4903240b63781ac0ded3ccba226f7cdfb5ad9d99017aa22d

//! The arm of `step` for the event `Propose`.

use crate::{
    at, at_mut, narrow, quiet, taken, Int, Message, MessageCase, MessageSeq3, Node, NodeOut,
    Status, N, NO_BALLOT, NO_DECREE, NUMBER, OLIVE_DAY,
};

/// From the arm `e.tag = "Propose"` of `Step` (ParliamentLegislator.tla:157).
pub(crate) fn step_propose(s: Node, e_num: Int, e_d: Int) -> NodeOut {
    if ((s.status == Status::Polling) && (i32::from(s.last_tried) != NO_BALLOT))
        && ((i32::from(at(&s.decree, i32::from(e_num))) == NO_DECREE)
            && (i32::from(at(&s.outcome, i32::from(e_num))) == NO_DECREE))
        && ((if i32::from(at(&s.max_vote, i32::from(e_num)).dec) != NO_DECREE {
            i32::from(at(&s.max_vote, i32::from(e_num)).dec)
        } else {
            if NUMBER
                .iter()
                .copied()
                .any(|k| (k > i32::from(e_num)) && taken(s, k))
            {
                OLIVE_DAY
            } else {
                if (i32::from(e_d) != OLIVE_DAY)
                    && NUMBER
                        .iter()
                        .copied()
                        .all(|k| !(k < i32::from(e_num)) || taken(s, k))
                {
                    i32::from(e_d)
                } else {
                    NO_DECREE
                }
            }
        }) != NO_DECREE)
    {
        let dec = if i32::from(at(&s.max_vote, i32::from(e_num)).dec) != NO_DECREE {
            i32::from(at(&s.max_vote, i32::from(e_num)).dec)
        } else {
            if NUMBER
                .iter()
                .copied()
                .any(|k| (k > i32::from(e_num)) && taken(s, k))
            {
                OLIVE_DAY
            } else {
                if (i32::from(e_d) != OLIVE_DAY)
                    && NUMBER
                        .iter()
                        .copied()
                        .all(|k| !(k < i32::from(e_num)) || taken(s, k))
                {
                    i32::from(e_d)
                } else {
                    NO_DECREE
                }
            }
        };
        NodeOut {
            node: {
                let mut r = s;
                if let Some(slot) = at_mut(&mut r.decree, i32::from(e_num)) {
                    *slot = narrow(dec);
                }
                r
            },
            out: MessageSeq3::from_fn(N, |k| {
                Message(MessageCase::BeginBallot {
                    to: narrow(k - 1),
                    b: s.last_tried,
                    q: s.quorum,
                    num: e_num,
                    d: narrow(dec),
                })
            }),
        }
    } else {
        quiet(s)
    }
}
