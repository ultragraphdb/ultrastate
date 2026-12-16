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
// Content:    sha256 a5d149d67542e94142c44f305bf4de9d28cad0afcd4ad0892a51341ffa36e625

//! The claims of `RaftCluster`.

use crate::{at, narrow, Entry, RaftCluster, Role, MAX_LOG, SERVER};

impl RaftCluster {
    /// `ElectionSafety` (RaftCluster.tla:78).
    #[must_use]
    pub fn election_safety(&self) -> bool {
        self.elected
            .iter()
            .all(|x| self.elected.iter().all(|y| !(x.0 == y.0) || (x.1 == y.1)))
    }

    /// `LogMatching` (RaftCluster.tla:93).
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

    /// `LeaderCompleteness` (RaftCluster.tla:102).
    #[must_use]
    pub fn leader_completeness(&self) -> bool {
        self.committed.iter().all(|c| {
            SERVER.iter().copied().all(|p| {
                !((at(&self.nodes, p).state == Role::Leader)
                    && (i32::from(at(&self.nodes, p).current_term) > c.1))
                    || ((c.0 <= at(&self.nodes, p).log.len())
                        && (at(&self.nodes, p).log.item(c.0)
                            == (Entry {
                                term: narrow(c.2),
                                val: narrow(c.3),
                            })))
            })
        })
    }

    /// `StateMachineSafety` (RaftCluster.tla:109).
    #[must_use]
    pub fn state_machine_safety(&self) -> bool {
        self.applied.iter().all(|c| {
            self.applied
                .iter()
                .all(|d| !(c.0 == d.0) || ((c.1 == d.1) && (c.2 == d.2)))
        })
    }
}
