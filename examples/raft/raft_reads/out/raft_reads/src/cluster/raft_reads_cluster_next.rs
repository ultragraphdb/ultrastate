// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 03770c48deefb8482eb3c2f170d2ae6af7879f85616895f1e86fd840c1c6ff21

//! The step of `RaftReadsCluster`.

use crate::{at, at_mut, step, Action, Event, EventCase, RaftReadsCluster};

impl RaftReadsCluster {
    /// `Take(p, e)` (RaftReadsCluster.tla:41) for `action`, one of `self.actions()`: the next
    /// state, or `None` where the step changes no node and sends no message `net` lacks.
    #[must_use]
    pub fn next(&self, action: Action) -> Option<Self> {
        let (p, e) = (action.node(), action.event());
        let r = step(at(&self.nodes, p), e);
        if r.node == at(&self.nodes, p) && r.out.iter().all(|m| self.net.contains(m)) {
            return None;
        }
        let asked = if i32::from(r.node.sent) > i32::from(at(&self.nodes, p).sent) {
            self.asked
                .with((p, i32::from(r.node.term), i32::from(r.node.sent)))
        } else {
            self.asked
        };
        let still = match e {
            Event(EventCase::Check {
                from: e_from,
                term: e_term,
                read: e_read,
                ..
            }) => {
                if i32::from(at(&self.nodes, p).term) == i32::from(e_term) {
                    self.still
                        .with((i32::from(e_from), i32::from(e_term), i32::from(e_read), p))
                } else {
                    self.still
                }
            }
            _ => self.still,
        };
        let answered = if i32::from(r.node.done) > i32::from(at(&self.nodes, p).done) {
            self.answered
                .with((p, i32::from(r.node.term), i32::from(r.node.done)))
        } else {
            self.answered
        };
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
            asked,
            still,
            answered,
        })
    }
}
