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
// Content:    sha256 3fd41dc40d842d98ea1c24f05555ee8ee0695736ad5d506d3527e846749396cb

//! The variants of `Message` and their fields.

use crate::Int;

/// The variants of `Message` (RaftSessions.tla:43) and their fields, as `Message::case` gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MessageCase {
    /// `tag = "Snapshot"`.
    Snapshot {
        /// `to` (RaftSessions.tla:43).
        to: Int,
        /// `at` (RaftSessions.tla:43).
        at: Int,
        /// `last` (RaftSessions.tla:43).
        last: [Int; 2],
    },
}
