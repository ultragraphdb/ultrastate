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
// Content:    sha256 0a850fe5e893be252fa05d501f86ca5c6eb4e87ed5ffd7369e53e14f9e7d1228

//! The step of `SynodCluster`.

use crate::{at, at_mut, step, Action, SynodCluster};

impl SynodCluster {
    /// `Take(p, e)` (SynodCluster.tla:33) for `action`, one of `self.actions()`: the next state, or
    /// `None` where the step changes no node and sends no message `net` lacks.
    #[must_use]
    pub fn next(&self, action: Action) -> Option<Self> {
        let (p, e) = (action.node(), action.event());
        let r = step(at(&self.nodes, p), e);
        if r.node == at(&self.nodes, p) && r.out.is_none_or(|m| self.net.contains(m)) {
            return None;
        }
        let votes = if i32::from(r.node.prev_bal) != i32::from(at(&self.nodes, p).prev_bal) {
            {
                let mut r_2 = self.votes;
                if let Some(slot_2) = at_mut(&mut r_2, p) {
                    let old = *slot_2;
                    *slot_2 = old.with((i32::from(r.node.prev_bal), i32::from(r.node.prev_dec)));
                }
                r_2
            }
        } else {
            self.votes
        };
        let mut nodes = self.nodes;
        if let Some(slot) = at_mut(&mut nodes, p) {
            *slot = r.node;
        }
        let mut net = self.net;
        if let Some(m) = r.out {
            net = net.with(m);
        }
        Some(Self { nodes, net, votes })
    }
}
