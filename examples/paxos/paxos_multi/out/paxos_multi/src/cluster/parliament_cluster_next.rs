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
// Content:    sha256 9057f88dbfaba1f8c2776e134cabea9b958bad92bb4c427a0b65e1758f0396b8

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
        let votes = if (r.node.prev_bal == at(&self.nodes, p).prev_bal)
            && (r.node.prev_dec == at(&self.nodes, p).prev_dec)
        {
            self.votes
        } else {
            {
                let mut r_2 = self.votes;
                if let Some(slot_2) = at_mut(&mut r_2, p) {
                    *slot_2 = NUMBER.map(|k| {
                        if (i32::from(at(&r.node.prev_bal, k))
                            != i32::from(at(&at(&self.nodes, p).prev_bal, k)))
                            || (i32::from(at(&r.node.prev_dec, k))
                                != i32::from(at(&at(&self.nodes, p).prev_dec, k)))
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
