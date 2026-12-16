// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:54:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 f1b297c094aae60faa23cc7ba2b18033f166e6b0fd63e805ba15fbd2d2ba6aad
// Commit:     d7e03d915223 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 2ff322a4754d6d4933113837bebc85df8064f020172d618db3e9cb20846f8564

//! The node, generated from `ParliamentLegislator.tla`: its types, `step` and `init_node`.
//! `no_std`, no heap, no `unsafe`, and no implicit panic: a function is read through `at`, written
//! through `at_mut`, and every integer is stored as `Int` and computed in `i32`. The tests of the
//! crate that explores it hold `step` to the specification's `Step`.
//!
//! The crate holds the cluster of `ParliamentCluster.tla` too: its state `ParliamentCluster`, the
//! initial state `init`, the actions of a state, and the step `next`. The invariant `Consistent` is
//! a method of the state. The checks decide `TypeOK`, `OutcomeChosen`, `Ordering`, which the crate
//! does not.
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
