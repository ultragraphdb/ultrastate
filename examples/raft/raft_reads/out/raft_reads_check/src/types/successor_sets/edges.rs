// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 74e345541b444cb8ea59f8e3198138d3ca5e75796ce7e0e2b3c445f3a9d87118

//! The type `Edges`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use dashmap::DashMap;
use raft_reads::RaftReadsCluster;
use ultrastate_tla::Oracle;

/// The state successor sets share among their clones: the oracle, the counts, in the order of
/// [`EdgeCounts`](crate::EdgeCounts), the first disagreement, and, in `tla-rs`'s search, the
/// generated states reached.
pub(super) struct Edges {
    pub(super) oracle: Oracle,
    pub(super) counts: [AtomicUsize; 5],
    pub(super) failure: Mutex<Option<String>>,
    pub(super) reached: DashMap<u64, Reached>,
}

/// A generated state reached in `tla-rs`'s search, kept under `tla-rs`'s fingerprint of its α.
pub(super) struct Reached {
    /// The state's hash.
    pub(super) hash: u64,
    /// The state, until the search expands it.
    pub(super) state: Option<Box<RaftReadsCluster>>,
}
