// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 fe20911742b40afe1ef1db31f64854c91e28e63feba46d707922721b67625630

//! The type `Edges`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use dashmap::DashMap;
use raft::RaftCluster;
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
    pub(super) state: Option<Box<RaftCluster>>,
}
