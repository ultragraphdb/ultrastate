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
// Content:    sha256 006db07feefff9d78ae385a6aa3d11e6adac4c25c46eaec10a7250cae5864f0e

//! The arm of `step` for the event `TryNewBallot`.

use crate::{
    blank, narrow, owner, prefix, quiet, Int, Message, MessageCase, MessageSeq3, Node, NodeOut,
    Status, N,
};

/// From the arm `e.tag = "TryNewBallot"` of `Step` (ParliamentLegislator.tla:126).
pub(crate) fn step_try_new_ballot(s: Node, e_b: Int) -> NodeOut {
    if (e_b > s.last_tried) && (owner(i32::from(e_b)) == i32::from(s.me)) {
        NodeOut {
            node: {
                let mut r = blank(s);
                r.last_tried = e_b;
                r.status = Status::Trying;
                r
            },
            out: MessageSeq3::from_fn(N, |k| {
                Message(MessageCase::NextBallot {
                    to: narrow(k - 1),
                    b: e_b,
                    n: narrow(prefix(s)),
                })
            }),
        }
    } else {
        quiet(s)
    }
}
