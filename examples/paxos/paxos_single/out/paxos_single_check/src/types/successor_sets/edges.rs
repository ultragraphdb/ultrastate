// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 00:17:05 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 eaaa560d73f56fbf750ac3fb587d80ab7c5eb98025fd744c81b8d2522ec3dda7

//! The type `Edges`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use dashmap::DashMap;
use paxos_single::SynodCluster;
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
    pub(super) state: Option<Box<SynodCluster>>,
}
