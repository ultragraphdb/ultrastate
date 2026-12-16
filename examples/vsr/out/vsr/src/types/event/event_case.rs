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
// Content:    sha256 5f2f0a15eec5d31922b32566d4470da33ae35603083845e1998ba8555f14361c

//! The variants of `Event` and their fields.

use crate::{Int, IntSeq1};

/// The variants of `Event` (VsrReplica.tla:86) and their fields, as `Event::case` gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EventCase {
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
    /// `tag = "Prepare"`.
    Prepare {
        /// `to` (VsrReplica.tla:70).
        to: Int,
        /// `v` (VsrReplica.tla:70).
        v: Int,
        /// `op` (VsrReplica.tla:70).
        op: Int,
        /// `n` (VsrReplica.tla:70).
        n: Int,
        /// `k` (VsrReplica.tla:71).
        k: Int,
    },
    /// `tag = "PrepareOk"`.
    PrepareOk {
        /// `to` (VsrReplica.tla:72).
        to: Int,
        /// `v` (VsrReplica.tla:72).
        v: Int,
        /// `n` (VsrReplica.tla:72).
        n: Int,
        /// `i` (VsrReplica.tla:72).
        i: Int,
    },
    /// `tag = "Commit"`.
    Commit {
        /// `to` (VsrReplica.tla:73).
        to: Int,
        /// `v` (VsrReplica.tla:73).
        v: Int,
        /// `k` (VsrReplica.tla:73).
        k: Int,
    },
    /// `tag = "StartViewChange"`.
    StartViewChange {
        /// `to` (VsrReplica.tla:74).
        to: Int,
        /// `v` (VsrReplica.tla:74).
        v: Int,
        /// `i` (VsrReplica.tla:74).
        i: Int,
    },
    /// `tag = "DoViewChange"`.
    DoViewChange {
        /// `to` (VsrReplica.tla:75).
        to: Int,
        /// `v` (VsrReplica.tla:75).
        v: Int,
        /// `l` (VsrReplica.tla:75).
        l: IntSeq1,
        /// `vn` (VsrReplica.tla:75).
        vn: Int,
        /// `k` (VsrReplica.tla:76).
        k: Int,
        /// `i` (VsrReplica.tla:76).
        i: Int,
    },
    /// `tag = "StartView"`.
    StartView {
        /// `to` (VsrReplica.tla:77).
        to: Int,
        /// `v` (VsrReplica.tla:77).
        v: Int,
        /// `l` (VsrReplica.tla:77).
        l: IntSeq1,
        /// `k` (VsrReplica.tla:77).
        k: Int,
    },
    /// `tag = "Recovery"`.
    Recovery {
        /// `to` (VsrReplica.tla:78).
        to: Int,
        /// `i` (VsrReplica.tla:78).
        i: Int,
        /// `x` (VsrReplica.tla:78).
        x: Int,
    },
    /// `tag = "RecoveryResponse"`.
    RecoveryResponse {
        /// `to` (VsrReplica.tla:79).
        to: Int,
        /// `v` (VsrReplica.tla:79).
        v: Int,
        /// `x` (VsrReplica.tla:79).
        x: Int,
        /// `l` (VsrReplica.tla:79).
        l: IntSeq1,
        /// `k` (VsrReplica.tla:80).
        k: Int,
        /// `j` (VsrReplica.tla:80).
        j: Int,
    },
}
