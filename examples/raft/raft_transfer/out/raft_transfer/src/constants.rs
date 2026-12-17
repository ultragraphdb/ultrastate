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
// Content:    sha256 b60f285b0a571948f69b71b451389bb98169b0cdd2183b55677e24ca45ef5826

//! The model's constants, the specification's constant operators, the domains and the local events.

use crate::{Event, EventCase};

/// The model's `N` (RaftTransfer.tla:26).
pub const N: i32 = 2;

/// The model's `MaxTerm` (RaftTransfer.tla:27).
pub const MAX_TERM: i32 = 2;

/// From `Nil` (RaftTransfer.tla:32).
pub const NIL: i32 = -1;

/// The values of `Server` (RaftTransfer.tla:30).
pub const SERVER: [i32; 2] = [0, 1];

/// The values of `LocalEvent` (RaftTransfer.tla:45).
pub const LOCAL_EVENT: [Event; 12] = [
    Event(EventCase::Raft {
        term: 0,
        leads: false,
    }),
    Event(EventCase::Raft {
        term: 0,
        leads: true,
    }),
    Event(EventCase::Raft {
        term: 1,
        leads: false,
    }),
    Event(EventCase::Raft {
        term: 1,
        leads: true,
    }),
    Event(EventCase::Raft {
        term: 2,
        leads: false,
    }),
    Event(EventCase::Raft {
        term: 2,
        leads: true,
    }),
    Event(EventCase::Transfer { server: 0 }),
    Event(EventCase::Transfer { server: 1 }),
    Event(EventCase::Holds { server: 0 }),
    Event(EventCase::Holds { server: 1 }),
    Event(EventCase::Abort),
    Event(EventCase::Restart),
];
