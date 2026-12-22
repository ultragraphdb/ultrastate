// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 75c0c1865b997d2d0ed8d3f3503c590810b0cb363e292551943beb2882b10f87

//! The model's constants, the specification's constant operators, the domains and the local events.

use crate::{Event, EventCase};

/// The model's `N` (RaftServer.tla:20).
pub const N: i32 = 3;

/// The model's `MaxTerm` (RaftServer.tla:21).
pub const MAX_TERM: i32 = 1;

/// The model's `MaxLog` (RaftServer.tla:22).
pub const MAX_LOG: i32 = 2;

/// The model's `MaxValue` (RaftServer.tla:23).
pub const MAX_VALUE: i32 = 0;

/// From `Nil` (RaftServer.tla:30).
pub const NIL: i32 = -1;

/// The values of `Index` (RaftServer.tla:28).
pub const INDEX: [i32; 3] = [0, 1, 2];

/// The values of `Server` (RaftServer.tla:26).
pub const SERVER: [i32; 3] = [0, 1, 2];

/// The values of `Value` (RaftServer.tla:29).
pub const VALUE: [i32; 1] = [0];

/// The values of `LocalEvent` (RaftServer.tla:56).
pub const LOCAL_EVENT: [Event; 3] = [
    Event(EventCase::Timeout),
    Event(EventCase::Restart),
    Event(EventCase::ClientRequest { v: 0 }),
];
