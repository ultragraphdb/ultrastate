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
// Content:    sha256 69a9145657944b141a7ff64a16fe868417d57244054723b9dcf40360e428214c

//! The type `Edges`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use dashmap::DashMap;
use election::ElectionCluster;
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
    pub(super) state: Option<Box<ElectionCluster>>,
}
