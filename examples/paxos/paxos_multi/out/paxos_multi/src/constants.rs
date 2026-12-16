// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 69e7489e452e6f215281a2fcafb930ffa6b89e3b98d22939dc74a2aa7a52b2bd

//! The model's constants, the specification's constant operators, the domains and the local events.

use crate::{Event, EventCase};

/// The model's `N` (ParliamentLegislator.tla:24).
pub const N: i32 = 3;

/// The model's `MaxBallot` (ParliamentLegislator.tla:25).
pub const MAX_BALLOT: i32 = 1;

/// The model's `MaxDecree` (ParliamentLegislator.tla:26).
pub const MAX_DECREE: i32 = 1;

/// The model's `MaxNumber` (ParliamentLegislator.tla:27).
pub const MAX_NUMBER: i32 = 1;

/// From `NoBallot` (ParliamentLegislator.tla:34).
pub const NO_BALLOT: i32 = -1;

/// From `NoDecree` (ParliamentLegislator.tla:35).
pub const NO_DECREE: i32 = -1;

/// From `OliveDay` (ParliamentLegislator.tla:44).
pub const OLIVE_DAY: i32 = 0;

/// The values of `Legislator` (ParliamentLegislator.tla:30).
pub const LEGISLATOR: [i32; 3] = [0, 1, 2];

/// The values of `Number` (ParliamentLegislator.tla:33).
pub const NUMBER: [i32; 2] = [0, 1];

/// The values of `LocalEvent` (ParliamentLegislator.tla:71).
pub const LOCAL_EVENT: [Event; 7] = [
    Event(EventCase::TryNewBallot { b: 0 }),
    Event(EventCase::TryNewBallot { b: 1 }),
    Event(EventCase::Propose { num: 0, d: 0 }),
    Event(EventCase::Propose { num: 0, d: 1 }),
    Event(EventCase::Propose { num: 1, d: 0 }),
    Event(EventCase::Propose { num: 1, d: 1 }),
    Event(EventCase::Forget),
];
