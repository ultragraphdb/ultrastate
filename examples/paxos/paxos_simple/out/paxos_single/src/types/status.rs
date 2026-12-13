// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 07:36:08 UTC
// Generator:  generate-spike 0.0.0 (gen2)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate c18e425b4c5a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Content:    sha256 f55ab1c0886f315a30b613d2948f7d3f82fc66669d89903a002b7d252b4e3395

//! The type `Status`.

/// `Status` (SynodPriest.tla:32).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Status {
    /// `"idle"`.
    Idle,
    /// `"trying"`.
    Trying,
    /// `"polling"`.
    Polling,
}
