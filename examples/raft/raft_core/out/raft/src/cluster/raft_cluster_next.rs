// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:50 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     04b8e772c7e5 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 1a84fed0700e380df5f2c2759b664e7855cc2238fc204662adcf45c17f3d36dd

//! The step of `RaftCluster`.

use crate::{
    at, at_mut, inherits_term_index_term_value_set, newly_applied_index_term_value_set,
    newly_committed_index_term_term_value_set, step, Action, RaftCluster, Role,
};

impl RaftCluster {
    /// `Take(p, e)` (RaftCluster.tla:82) for `action`, one of `self.actions()`: the next state, or
    /// `None` where the step changes no node and sends no message `net` lacks.
    #[must_use]
    pub fn next(&self, action: Action) -> Option<Self> {
        let (p, e) = (action.node(), action.event());
        let r = step(at(&self.nodes, p), e);
        if r.node == at(&self.nodes, p) && r.out.iter().all(|m| self.net.contains(m)) {
            return None;
        }
        let elected =
            if (r.node.state == Role::Leader) && (at(&self.nodes, p).state != Role::Leader) {
                self.elected.with((i32::from(r.node.current_term), p))
            } else {
                self.elected
            };
        let inherited =
            if (r.node.state == Role::Leader) && (at(&self.nodes, p).state != Role::Leader) {
                self.inherited
                    .union(inherits_term_index_term_value_set(r.node))
            } else {
                self.inherited
            };
        let committed = self
            .committed
            .union(newly_committed_index_term_term_value_set(
                r.node, self.net, r.out,
            ));
        let applied = self.applied.union(newly_applied_index_term_value_set(
            at(&self.nodes, p),
            r.node,
        ));
        let mut nodes = self.nodes;
        if let Some(slot) = at_mut(&mut nodes, p) {
            *slot = r.node;
        }
        let mut net = self.net;
        for m in r.out.iter() {
            net = net.with(m);
        }
        Some(Self {
            nodes,
            net,
            elected,
            inherited,
            committed,
            applied,
        })
    }
}
