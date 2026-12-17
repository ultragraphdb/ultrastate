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
// Content:    sha256 eaad483122b85469bf2e65189e9a6758442e70e38c84a90716181ff98d9b11eb

//! The claims of `RaftSessionsCluster`.

use crate::{bits, RaftSessionsCluster};

impl RaftSessionsCluster {
    /// `RunsOnce` (RaftSessionsCluster.tla:74).
    #[must_use]
    pub fn runs_once(&self) -> bool {
        !self.agreed
            || bits(self.ran).all(|i| {
                bits(self.ran).all(|j| !(self.log.item(i) == self.log.item(j)) || (i == j))
            })
    }

    /// `SameEffect` (RaftSessionsCluster.tla:77).
    #[must_use]
    pub fn same_effect(&self) -> bool {
        !self.agreed || ((self.ran & self.skipped) == 0)
    }

    /// `NothingLost` (RaftSessionsCluster.tla:81).
    #[must_use]
    pub fn nothing_lost(&self) -> bool {
        !self.agreed
            || bits(self.skipped).all(|i| {
                bits(self.ran).any(|j| {
                    (j < i)
                        && (i32::from(self.log.item(j).client)
                            == i32::from(self.log.item(i).client))
                        && (i32::from(self.log.item(j).serial)
                            >= i32::from(self.log.item(i).serial))
                })
            })
    }
}
