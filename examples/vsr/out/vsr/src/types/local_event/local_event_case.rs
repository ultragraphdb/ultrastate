// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 1bbb9615f7f7d0bf26f3312bbdae48c1ba905a824a1ff8382862de4886754613

//! The variants of `LocalEvent` and their fields.

use crate::Int;

/// The variants of `LocalEvent` (VsrReplica.tla:82) and their fields, as `LocalEvent::case` gives
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LocalEventCase {
    /// `tag = "ClientRequest"`.
    ClientRequest {
        /// `op` (VsrReplica.tla:83).
        op: Int,
    },
    /// `tag = "Timeout"`.
    Timeout,
    /// `tag = "SendCommit"`.
    SendCommit,
    /// `tag = "SendDoViewChange"`.
    SendDoViewChange,
    /// `tag = "Crash"`.
    Crash,
}
