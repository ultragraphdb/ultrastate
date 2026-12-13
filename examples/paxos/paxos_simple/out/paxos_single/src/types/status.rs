// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 07:42:48 UTC
// Generator:  generate-spike 0.0.0 (gen2)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 0f8e3cba64fe, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Command:    gen2 --multiple_out_files --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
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
