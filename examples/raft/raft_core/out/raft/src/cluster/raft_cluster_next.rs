// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 e1766a2cff7c40534eeac097f53cccfd3e7b7b298d256c1d09a727253209f7a6

//! The step of `RaftCluster`.

use crate::{
    at, at_mut, log_of_term_index_term_value_set, newly_applied_index_term_value_set, step, Action,
    RaftCluster, Role,
};

impl RaftCluster {
    /// `Take(p, e)` (RaftCluster.tla:78) for `action`, one of `self.actions()`: the next state, or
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
        let leader_log = if r.node.state == Role::Leader {
            self.leader_log
                .union(log_of_term_index_term_value_set(r.node))
        } else {
            self.leader_log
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
            leader_log,
            applied,
        })
    }
}
