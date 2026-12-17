// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 bd0d9f05b4319cbd71d6b9f55d04066aa0182b1b95cc35d0b7d1b0658d0c2d8b

//! The model's constants, the specification's constant operators, the domains and the local events.

use crate::{Event, EventCase};

/// The model's `N` (ElectionNode.tla:18).
pub const N: i32 = 3;

/// From `NoVote` (ElectionNode.tla:22).
pub const NO_VOTE: i32 = -1;

/// The values of `Id` (ElectionNode.tla:21).
pub const ID: [i32; 3] = [0, 1, 2];

/// The values of `LocalEvent` (ElectionNode.tla:31).
pub const LOCAL_EVENT: [Event; 5] = [
    Event(EventCase::Campaign { to: 0 }),
    Event(EventCase::Campaign { to: 1 }),
    Event(EventCase::Campaign { to: 2 }),
    Event(EventCase::Win),
    Event(EventCase::Crash),
];
