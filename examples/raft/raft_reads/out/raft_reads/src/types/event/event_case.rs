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
// Content:    sha256 bcb5bdf88d6f75daa79fac322572fa97c0824580d44a3e737a272e0c886e8990

//! The variants of `Event` and their fields.

use crate::Int;

/// The variants of `Event` (RaftReads.tla:47) and their fields, as `Event::case` gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EventCase {
    /// `tag = "Raft"`.
    Raft {
        /// `term` (RaftReads.tla:46).
        term: Int,
        /// `ready` (RaftReads.tla:46).
        ready: Int,
    },
    /// `tag = "Ask"`.
    Ask,
    /// `tag = "Restart"`.
    Restart,
    /// `tag = "Check"`.
    Check {
        /// `to` (RaftReads.tla:44).
        to: Int,
        /// `from` (RaftReads.tla:44).
        from: Int,
        /// `term` (RaftReads.tla:44).
        term: Int,
        /// `read` (RaftReads.tla:44).
        read: Int,
    },
    /// `tag = "Answer"`.
    Answer {
        /// `to` (RaftReads.tla:45).
        to: Int,
        /// `from` (RaftReads.tla:45).
        from: Int,
        /// `term` (RaftReads.tla:45).
        term: Int,
        /// `read` (RaftReads.tla:45).
        read: Int,
    },
}
