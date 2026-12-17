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
// Content:    sha256 ea43cde9ab9e17d8e066075378f9ac636d4b1aae0d6c25ad0070285bd39312db

//! Successor sets as the observer of an exploration.

use raft_sessions::{Action, RaftSessionsCluster};
use ultrastate_sweep::ExpansionObserver;

use crate::{RaftSessionsClusterModel, SuccessorSets};

impl ExpansionObserver<RaftSessionsClusterModel> for SuccessorSets {
    /// Compares the successors of `state` by `actions`.
    fn expanded(
        &self,
        _: &RaftSessionsClusterModel,
        state: &RaftSessionsCluster,
        actions: &[Action],
    ) {
        self.check(state, actions);
    }
}
