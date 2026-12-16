// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 3e8c423cd43de68d1d4225d973b31e553ddd0970ef5f99f8b77add775255883c

//! The model's constants, the specification's constant operators, the domains and the local events.

use crate::{Event, EventCase};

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
    Event(EventCase::TryNewBallot { b: 0 }),
    Event(EventCase::TryNewBallot { b: 1 }),
    Event(EventCase::SendNextBallot { to: 0 }),
    Event(EventCase::SendNextBallot { to: 1 }),
    Event(EventCase::SendNextBallot { to: 2 }),
    Event(EventCase::SendBeginBallot { to: 0 }),
    Event(EventCase::SendBeginBallot { to: 1 }),
    Event(EventCase::SendBeginBallot { to: 2 }),
    Event(EventCase::SendSuccess { to: 0 }),
    Event(EventCase::SendSuccess { to: 1 }),
    Event(EventCase::SendSuccess { to: 2 }),
    Event(EventCase::StartPolling { q: 0, d: 0 }),
    Event(EventCase::StartPolling { q: 0, d: 1 }),
    Event(EventCase::StartPolling { q: 1, d: 0 }),
    Event(EventCase::StartPolling { q: 1, d: 1 }),
    Event(EventCase::StartPolling { q: 2, d: 0 }),
    Event(EventCase::StartPolling { q: 2, d: 1 }),
    Event(EventCase::StartPolling { q: 3, d: 0 }),
    Event(EventCase::StartPolling { q: 3, d: 1 }),
    Event(EventCase::StartPolling { q: 4, d: 0 }),
    Event(EventCase::StartPolling { q: 4, d: 1 }),
    Event(EventCase::StartPolling { q: 5, d: 0 }),
    Event(EventCase::StartPolling { q: 5, d: 1 }),
    Event(EventCase::StartPolling { q: 6, d: 0 }),
    Event(EventCase::StartPolling { q: 6, d: 1 }),
    Event(EventCase::StartPolling { q: 7, d: 0 }),
    Event(EventCase::StartPolling { q: 7, d: 1 }),
    Event(EventCase::SendLastVote),
    Event(EventCase::SendVoted),
    Event(EventCase::Succeed),
    Event(EventCase::Forget),
];
