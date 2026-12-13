// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 09:31:36 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 8ea796b6736b, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Command:    gen --multiple_out_files --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 7f47d6cc5601af8735e2429d5548cf382ae8384277a4c65f3529748413b2f850

//! The model's constants, the specification's constant operators, the domains and the local events.

use crate::Event;

/// The model's `N`.
pub const N: i32 = 3;

/// The model's `MAX_BALLOT`.
pub const MAX_BALLOT: i32 = 1;

/// The model's `MAX_DECREE`.
pub const MAX_DECREE: i32 = 1;

/// From `NO_BALLOT` (SynodPriest.tla:28).
pub const NO_BALLOT: i32 = -1;

/// From `NO_DECREE` (SynodPriest.tla:29).
pub const NO_DECREE: i32 = -1;

/// The domain `BALLOT`.
pub const BALLOT: [i32; 2] = [0, 1];

/// The domain `PRIEST`.
pub const PRIEST: [i32; 3] = [0, 1, 2];

/// The values of `LocalEvent` (SynodPriest.tla:54).
pub const LOCAL_EVENT: [Event; 31] = [
    Event::TryNewBallot { b: 0 },
    Event::TryNewBallot { b: 1 },
    Event::SendNextBallot { to: 0 },
    Event::SendNextBallot { to: 1 },
    Event::SendNextBallot { to: 2 },
    Event::SendBeginBallot { to: 0 },
    Event::SendBeginBallot { to: 1 },
    Event::SendBeginBallot { to: 2 },
    Event::SendSuccess { to: 0 },
    Event::SendSuccess { to: 1 },
    Event::SendSuccess { to: 2 },
    Event::StartPolling { q: 0, d: 0 },
    Event::StartPolling { q: 0, d: 1 },
    Event::StartPolling { q: 1, d: 0 },
    Event::StartPolling { q: 1, d: 1 },
    Event::StartPolling { q: 2, d: 0 },
    Event::StartPolling { q: 2, d: 1 },
    Event::StartPolling { q: 3, d: 0 },
    Event::StartPolling { q: 3, d: 1 },
    Event::StartPolling { q: 4, d: 0 },
    Event::StartPolling { q: 4, d: 1 },
    Event::StartPolling { q: 5, d: 0 },
    Event::StartPolling { q: 5, d: 1 },
    Event::StartPolling { q: 6, d: 0 },
    Event::StartPolling { q: 6, d: 1 },
    Event::StartPolling { q: 7, d: 0 },
    Event::StartPolling { q: 7, d: 1 },
    Event::SendLastVote,
    Event::SendVoted,
    Event::Succeed,
    Event::Forget,
];
