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
// Content:    sha256 70060946be065d59e6ddd6f6427e43165f3b83dd3cb5018870d7be85c24194ed

//! The variants of `Event` and their fields.

use crate::Int;

/// The variants of `Event` (RaftTransfer.tla:48) and their fields, as `Event::case` gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EventCase {
    /// `tag = "Raft"`.
    Raft {
        /// `term` (RaftTransfer.tla:45).
        term: Int,
        /// `leads` (RaftTransfer.tla:45).
        leads: bool,
    },
    /// `tag = "Transfer"`.
    Transfer {
        /// `server` (RaftTransfer.tla:46).
        server: Int,
    },
    /// `tag = "Holds"`.
    Holds {
        /// `server` (RaftTransfer.tla:46).
        server: Int,
    },
    /// `tag = "Abort"`.
    Abort,
    /// `tag = "Restart"`.
    Restart,
    /// `tag = "TimeoutNow"`.
    TimeoutNow {
        /// `to` (RaftTransfer.tla:43).
        to: Int,
        /// `term` (RaftTransfer.tla:43).
        term: Int,
    },
}
