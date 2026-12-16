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
// Content:    sha256 8d53b98baf6bc094804416f7df32f0cf0fe82b92d25f95570c7b798e6668a7c3

//! The step of `ParliamentCluster`.

use crate::{at, at_mut, step, Action, ParliamentCluster, NUMBER};

impl ParliamentCluster {
    /// `Take(p, e)` (ParliamentCluster.tla:43) for `action`, one of `self.actions()`: the next
    /// state, or `None` where the step changes no node and sends no message `net` lacks.
    #[must_use]
    pub fn next(&self, action: Action) -> Option<Self> {
        let (p, e) = (action.node(), action.event());
        let r = step(at(&self.nodes, p), e);
        if r.node == at(&self.nodes, p) && r.out.iter().all(|m| self.net.contains(m)) {
            return None;
        }
        let votes = if r.node.prev_bal == at(&self.nodes, p).prev_bal {
            self.votes
        } else {
            {
                let mut r_2 = self.votes;
                if let Some(slot_2) = at_mut(&mut r_2, p) {
                    *slot_2 = NUMBER.map(|k| {
                        if i32::from(at(&r.node.prev_bal, k))
                            != i32::from(at(&at(&self.nodes, p).prev_bal, k))
                        {
                            at(&at(&self.votes, p), k).with((
                                i32::from(at(&r.node.prev_bal, k)),
                                i32::from(at(&r.node.prev_dec, k)),
                            ))
                        } else {
                            at(&at(&self.votes, p), k)
                        }
                    });
                }
                r_2
            }
        };
        let mut nodes = self.nodes;
        if let Some(slot) = at_mut(&mut nodes, p) {
            *slot = r.node;
        }
        let mut net = self.net;
        for m in r.out.iter() {
            net = net.with(m);
        }
        Some(Self { nodes, net, votes })
    }
}
