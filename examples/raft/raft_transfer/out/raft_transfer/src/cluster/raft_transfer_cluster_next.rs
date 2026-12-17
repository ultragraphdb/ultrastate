// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 19607fdadc3e521f7006f0db8e13bf1c2d69ab685df8aadb144bfb24539396f7

//! The step of `RaftTransferCluster`.

use crate::{at, at_mut, step, Action, Event, EventCase, RaftTransferCluster};

impl RaftTransferCluster {
    /// `Take(p, e)` (RaftTransferCluster.tla:38) for `action`, one of `self.actions()`: the next
    /// state, or `None` where the step changes no node and sends no message `net` lacks.
    #[must_use]
    pub fn next(&self, action: Action) -> Option<Self> {
        let (p, e) = (action.node(), action.event());
        let r = step(at(&self.nodes, p), e);
        if r.node == at(&self.nodes, p) && r.out.is_none_or(|m| self.net.contains(m)) {
            return None;
        }
        let begun = match e {
            Event(EventCase::Transfer { .. }) => {
                if i32::from(r.node.target) != i32::from(at(&self.nodes, p).target) {
                    self.begun
                        .with((i32::from(r.node.term), p, i32::from(r.node.target)))
                } else {
                    self.begun
                }
            }
            _ => self.begun,
        };
        let held = match e {
            Event(EventCase::Holds { server: e_server }) => {
                if i32::from(e_server) == i32::from(at(&self.nodes, p).target) {
                    self.held
                        .with((i32::from(at(&self.nodes, p).term), i32::from(e_server)))
                } else {
                    self.held
                }
            }
            _ => self.held,
        };
        let mut nodes = self.nodes;
        if let Some(slot) = at_mut(&mut nodes, p) {
            *slot = r.node;
        }
        let mut net = self.net;
        if let Some(m) = r.out {
            net = net.with(m);
        }
        Some(Self {
            nodes,
            net,
            begun,
            held,
        })
    }
}
