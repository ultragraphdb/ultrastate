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
// Content:    sha256 2d428ba19c8a8fcd63750b3ecdbe2ae0f367f837b65e624a61fb4cd6140f56c6

//! The model's constants, the specification's constant operators, the domains and the local events.

use crate::{Event, EventCase};

/// The model's `N` (VsrReplica.tla:24).
pub const N: i32 = 3;

/// The model's `MaxView` (VsrReplica.tla:25).
pub const MAX_VIEW: i32 = 1;

/// The model's `MaxLog` (VsrReplica.tla:26).
pub const MAX_LOG: i32 = 1;

/// The model's `MaxOp` (VsrReplica.tla:27).
pub const MAX_OP: i32 = 1;

/// The model's `MaxNonce` (VsrReplica.tla:28).
pub const MAX_NONCE: i32 = 1;

/// The model's `FirstFaulty` (VsrReplica.tla:29).
pub const FIRST_FAULTY: i32 = 1;

/// The model's `LastFaulty` (VsrReplica.tla:29).
pub const LAST_FAULTY: i32 = 2;

/// From `F` (VsrReplica.tla:100).
pub const F: i32 = 1;

/// From `NoView` (VsrReplica.tla:36).
pub const NO_VIEW: i32 = -1;

/// From `NoCommit` (VsrReplica.tla:41).
pub const NO_COMMIT: i32 = -1;

/// From `NoNonce` (VsrReplica.tla:44).
pub const NO_NONCE: i32 = 0;

/// The values of `OpNum` (VsrReplica.tla:40).
pub const OP_NUM: [i32; 2] = [0, 1];

/// The values of `Replica` (VsrReplica.tla:34).
pub const REPLICA: [i32; 3] = [0, 1, 2];

/// The values of `LocalEvent` (VsrReplica.tla:82).
pub const LOCAL_EVENT: [Event; 6] = [
    Event(EventCase::ClientRequest { op: 0 }),
    Event(EventCase::ClientRequest { op: 1 }),
    Event(EventCase::Timeout),
    Event(EventCase::SendCommit),
    Event(EventCase::SendDoViewChange),
    Event(EventCase::Crash),
];
