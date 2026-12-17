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
// Content:    sha256 9e2289a05ce5ca37e9c24afe3df164e4f329680ca9d404261eca40ca3f523632

//! The model's constants, the specification's constant operators, the domains and the local events.

use crate::{Event, EventCase};

/// The model's `N` (RaftSessions.tla:23).
pub const N: i32 = 2;

/// The model's `MaxClient` (RaftSessions.tla:24).
pub const MAX_CLIENT: i32 = 1;

/// The model's `MaxSerial` (RaftSessions.tla:25).
pub const MAX_SERIAL: i32 = 1;

/// The model's `MaxIndex` (RaftSessions.tla:26).
pub const MAX_INDEX: i32 = 2;

/// The values of `Client` (RaftSessions.tla:30).
pub const CLIENT: [i32; 2] = [0, 1];

/// The values of the set at RaftSessionsCluster.tla:32.
pub const DOM: [i32; 2] = [1, 2];

/// The values of the set at RaftSessionsCluster.tla:33.
pub const DOM_2: [i32; 2] = [1, 2];

/// The values of `Server` (RaftSessions.tla:29).
pub const SERVER: [i32; 2] = [0, 1];

/// The values of `LocalEvent` (RaftSessions.tla:46).
pub const LOCAL_EVENT: [Event; 5] = [
    Event(EventCase::Apply {
        client: 0,
        serial: 1,
    }),
    Event(EventCase::Apply {
        client: 1,
        serial: 1,
    }),
    Event(EventCase::Ship { to: 0 }),
    Event(EventCase::Ship { to: 1 }),
    Event(EventCase::Restart),
];
