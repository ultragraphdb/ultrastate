// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:20 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/spec examples/raft/spec/config/MCRaftCluster.cfg examples/raft/out
// Content:    sha256 85a790767e038f095f86f705fa20960ca441f3705d7a76b4525ffd15ca64aaad

//! The type `Edges`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use ultrastate_tla::Oracle;

/// The state successor sets share among their clones: the oracle, the counts, in the order of
/// [`EdgeCounts`](crate::EdgeCounts), and the first disagreement.
pub(super) struct Edges {
    pub(super) oracle: Oracle,
    pub(super) counts: [AtomicUsize; 5],
    pub(super) failure: Mutex<Option<String>>,
}
