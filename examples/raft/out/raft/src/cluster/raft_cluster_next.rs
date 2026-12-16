// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:47:30 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/spec/RaftServer.tla
// Inputs:     sha256 7a4bc257716eec3bf1da0e03e67465dc31589a402b74ebbb5426e540c65f7740
// Commit:     6eb8b1d88552 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/spec examples/raft/spec/MCRaftCluster.cfg examples/raft/out
// Content:    sha256 669b1ace5ef8063a5fe0c5a1c9ad7314a7582f359cd832d24cee08f779081eef

//! The step of `RaftCluster`.

use crate::{
    at, at_mut, newly_applied_index_term_value_set, newly_committed_index_term_term_value_set,
    step, Action, RaftCluster, Role,
};

impl RaftCluster {
    /// `Take(p, e)` (RaftCluster.tla:53) for `action`, one of `self.actions()`: the next state, or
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
        let committed = if r.node.state == Role::Leader {
            self.committed
                .union(newly_committed_index_term_term_value_set(
                    at(&self.nodes, p),
                    r.node,
                ))
        } else {
            self.committed
        };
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
            committed,
            applied,
        })
    }
}
