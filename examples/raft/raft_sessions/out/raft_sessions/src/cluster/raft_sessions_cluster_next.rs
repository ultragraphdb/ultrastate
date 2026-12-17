// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 93254a28c0a82b66125b22ea5b2a6b678f5ac8ca585212698ca14953ece58071

//! The step of `RaftSessionsCluster`.

use crate::{
    at, at_mut, bit, step, Action, Command, Event, EventCase, RaftSessionsCluster, MAX_INDEX,
};

impl RaftSessionsCluster {
    /// `Take(p, e)` (RaftSessionsCluster.tla:45) for `action`, one of `self.actions()`: the next
    /// state, or `None` where the step changes no node and sends no message `net` lacks.
    #[must_use]
    pub fn next(&self, action: Action) -> Option<Self> {
        let (p, e) = (action.node(), action.event());
        let r = step(at(&self.nodes, p), e);
        if r.node == at(&self.nodes, p) && r.out.is_none_or(|m| self.net.contains(m)) {
            return None;
        }
        let log = match e {
            Event(EventCase::Apply {
                client: e_client,
                serial: e_serial,
            }) => {
                if (i32::from(at(&self.nodes, p).at) == self.log.len())
                    && (self.log.len() < MAX_INDEX)
                {
                    self.log.push(Command {
                        client: e_client,
                        serial: e_serial,
                    })
                } else {
                    self.log
                }
            }
            _ => self.log,
        };
        let ran = if (i32::from(r.node.at) > i32::from(at(&self.nodes, p).at)) && r.node.run {
            self.ran | bit(i32::from(r.node.at))
        } else {
            self.ran
        };
        let skipped = match e {
            Event(EventCase::Apply { .. }) => {
                if (i32::from(r.node.at) > i32::from(at(&self.nodes, p).at)) && (!r.node.run) {
                    self.skipped | bit(i32::from(r.node.at))
                } else {
                    self.skipped
                }
            }
            _ => self.skipped,
        };
        let agreed = match e {
            Event(EventCase::Apply {
                client: e_client,
                serial: e_serial,
            }) => {
                self.agreed
                    && (!(i32::from(at(&self.nodes, p).at) < self.log.len())
                        || (self.log.item(i32::from(at(&self.nodes, p).at) + 1)
                            == (Command {
                                client: e_client,
                                serial: e_serial,
                            })))
            }
            _ => self.agreed,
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
            log,
            ran,
            skipped,
            agreed,
        })
    }
}
