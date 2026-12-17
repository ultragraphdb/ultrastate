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
// Content:    sha256 5dafe9d97183d2bb5fd51a397eedd1cd1f633424785b9e60f9192b965f27185b

//! The model's constants, the specification's constant operators, the domains and the local events.

use crate::{Event, EventCase};

/// The model's `N` (RaftReads.tla:24).
pub const N: i32 = 3;

/// The model's `MaxTerm` (RaftReads.tla:25).
pub const MAX_TERM: i32 = 1;

/// The model's `MaxIndex` (RaftReads.tla:26).
pub const MAX_INDEX: i32 = 1;

/// The model's `MaxRead` (RaftReads.tla:27).
pub const MAX_READ: i32 = 1;

/// The values of `Read` (RaftReads.tla:33).
pub const READ: [i32; 2] = [0, 1];

/// The values of `Server` (RaftReads.tla:30).
pub const SERVER: [i32; 3] = [0, 1, 2];

/// The values of `Term` (RaftReads.tla:31).
pub const TERM: [i32; 2] = [0, 1];

/// The values of `LocalEvent` (RaftReads.tla:46).
pub const LOCAL_EVENT: [Event; 6] = [
    Event(EventCase::Raft { term: 0, ready: 0 }),
    Event(EventCase::Raft { term: 0, ready: 1 }),
    Event(EventCase::Raft { term: 1, ready: 0 }),
    Event(EventCase::Raft { term: 1, ready: 1 }),
    Event(EventCase::Ask),
    Event(EventCase::Restart),
];
