// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 67e603347a9effc950a25d9ecd1d7e12b85dec578e8185909b74ffad33a24127

//! The model's constants, the specification's constant operators, the domains and the local events.

use crate::Event;

/// The model's `N` (SynodPriest.tla:20).
pub const N: i32 = 3;

/// The model's `MaxBallot` (SynodPriest.tla:21).
pub const MAX_BALLOT: i32 = 1;

/// The model's `MaxDecree` (SynodPriest.tla:22).
pub const MAX_DECREE: i32 = 1;

/// From `NoBallot` (SynodPriest.tla:28).
pub const NO_BALLOT: i32 = -1;

/// From `NoDecree` (SynodPriest.tla:29).
pub const NO_DECREE: i32 = -1;

/// The values of `Ballot` (SynodPriest.tla:26).
pub const BALLOT: [i32; 2] = [0, 1];

/// The values of `Priest` (SynodPriest.tla:25).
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
