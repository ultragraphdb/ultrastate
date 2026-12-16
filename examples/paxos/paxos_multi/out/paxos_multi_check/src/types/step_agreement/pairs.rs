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
// Content:    sha256 a45d6725f00394f8115a841064cd885c56106aac2626ef679a9f121fef2e37a5

//! The type `Pairs`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use dashmap::DashSet;
use paxos_multi::{Event, Node};
use ultrastate_tla::Oracle;

/// The state step agreement shares among its clones: the oracle, the pairs given, the pairs
/// checked, and the first disagreement.
pub(super) struct Pairs {
    pub(super) oracle: Oracle,
    pub(super) given: DashSet<(Node, Event)>,
    pub(super) shown: AtomicUsize,
    pub(super) checked: AtomicUsize,
    pub(super) failure: Mutex<Option<String>>,
}
