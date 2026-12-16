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
// Content:    sha256 9bb1651981926819578e48a4120a55a79361fa621963b918f3ded7d1beecdf48

//! The node, generated from `ParliamentLegislator.tla`: its types, `step` and `init_node`.
//! `no_std`, no heap, no `unsafe`, and no implicit panic: a function is read through `at`, written
//! through `at_mut`, and every integer is stored as `Int` and computed in `i32`. The tests of the
//! crate that explores it hold `step` to the specification's `Step`.
//!
//! The crate holds the cluster of `ParliamentCluster.tla` too: its state `ParliamentCluster`, the
//! initial state `init`, the actions of a state, and the step `next`. The invariant `Consistent` is
//! a method of the state. The checks decide `TypeOK`, `OutcomeChosen`, `Ordering`,
//! `OrderingInBallot`, which the crate does not.
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::indexing_slicing,
    clippy::as_conversions,
    clippy::cast_possible_truncation
)]

mod cluster;
mod constants;
mod operators;
mod step;
mod types;
mod utils;
pub use cluster::{Action, BallotDecreeSet, MessageSet, ParliamentCluster};
pub use constants::{
    LEGISLATOR, LOCAL_EVENT, MAX_BALLOT, MAX_DECREE, MAX_NUMBER, N, NO_BALLOT, NO_DECREE, NUMBER,
    OLIVE_DAY,
};
pub use operators::init_node;
pub(crate) use operators::{
    blank, is_majority, known, owner, prefix, quiet, reported, send, taken,
};
pub use step::step;
pub use types::{
    Event, EventCase, Int, LocalEvent, LocalEventCase, Message, MessageCase, MessageSeq3, Node,
    NodeOut, Set, Status, Vote,
};
pub(crate) use utils::{at, at_mut, bit, bit_in, card, digit, narrow, set_at, set_index, witness};
