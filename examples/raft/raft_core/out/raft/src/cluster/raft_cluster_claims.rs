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
// Content:    sha256 c6ce590c31134980c4002e870844fe45ca53f68573d67f7b7f0b1c9d2d5cf6a8

//! The claims of `RaftCluster`.

use crate::{at, is_committed, narrow, Entry, RaftCluster, Role, MAX_LOG, SERVER};

impl RaftCluster {
    /// `ElectionSafety` (RaftCluster.tla:103).
    #[must_use]
    pub fn election_safety(&self) -> bool {
        self.elected
            .iter()
            .all(|x| self.elected.iter().all(|y| !(x.0 == y.0) || (x.1 == y.1)))
    }

    /// `LogMatching` (RaftCluster.tla:118).
    #[must_use]
    pub fn log_matching(&self) -> bool {
        SERVER.iter().copied().all(|p| {
            SERVER.iter().copied().all(|q| {
                (1..=MAX_LOG).all(|i| {
                    !(((i <= at(&self.nodes, p).log.len()) && (i <= at(&self.nodes, q).log.len()))
                        && (i32::from(at(&self.nodes, p).log.item(i).term)
                            == i32::from(at(&self.nodes, q).log.item(i).term)))
                        || (1..=i).all(|j| {
                            at(&self.nodes, p).log.item(j) == at(&self.nodes, q).log.item(j)
                        })
                })
            })
        })
    }

    /// `LeaderCompleteness` (RaftCluster.tla:129).
    #[must_use]
    pub fn leader_completeness(&self) -> bool {
        self.leader_log.iter().all(|c| {
            !is_committed(self.leader_log, self.net, c.0, c.1)
                || (self
                    .elected
                    .iter()
                    .all(|x| !(x.0 > c.0) || self.leader_log.contains((x.0, c.1, c.2, c.3)))
                    && SERVER.iter().copied().all(|p| {
                        !((at(&self.nodes, p).state == Role::Leader)
                            && (i32::from(at(&self.nodes, p).current_term) > c.0))
                            || ((c.1 <= at(&self.nodes, p).log.len())
                                && (at(&self.nodes, p).log.item(c.1)
                                    == (Entry {
                                        term: narrow(c.2),
                                        val: narrow(c.3),
                                    })))
                    }))
        })
    }

    /// `AppliedCommitted` (RaftCluster.tla:140).
    #[must_use]
    pub fn applied_committed(&self) -> bool {
        self.applied.iter().all(|a| {
            self.leader_log.iter().any(|c| {
                (c.1 == a.0)
                    && (c.2 == a.1)
                    && (c.3 == a.2)
                    && is_committed(self.leader_log, self.net, c.0, c.1)
            })
        })
    }

    /// `StateMachineSafety` (RaftCluster.tla:145).
    #[must_use]
    pub fn state_machine_safety(&self) -> bool {
        self.applied.iter().all(|c| {
            self.applied
                .iter()
                .all(|d| !(c.0 == d.0) || ((c.1 == d.1) && (c.2 == d.2)))
        })
    }
}
