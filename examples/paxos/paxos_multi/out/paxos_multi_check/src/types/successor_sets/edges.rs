// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 00:24:28 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 89b92de3e643d2fe268d2fc5d7db064794d49008ac7493194f036f660ccaa653

//! The type `Edges`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use dashmap::DashMap;
use paxos_multi::ParliamentCluster;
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
    pub(super) state: Option<Box<ParliamentCluster>>,
}
