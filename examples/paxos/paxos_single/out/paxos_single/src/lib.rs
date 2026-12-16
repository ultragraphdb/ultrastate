// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 e8ed16495c6ca8850e70b4ade34de10e656c1db0a5faaf0c219caa5f443a94be

//! The Synod priest of *The Part-Time Parliament*, generated from `SynodPriest.tla`: its types,
//! `step` and `init_node`. `no_std`, no heap, no `unsafe`, and no implicit panic: a function is
//! read through `at`, written through `at_mut`, and every integer is stored as `Int` and computed
//! in `i32`. The tests of the crate that explores it hold `step` to the specification's `Step`.
//!
//! The crate holds the cluster of `SynodCluster.tla` too: its state `SynodCluster`, the initial
//! state `init`, the actions of a state, and the step `next`. The invariant `Consistent` is a
//! method of the state. The checks decide `TypeOK`, `OutcomeChosen`, `VotingSpec`, which the crate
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
pub use cluster::{Action, BallotDecreeSet, MessageSet, SynodCluster};
pub use constants::{BALLOT, LOCAL_EVENT, MAX_BALLOT, MAX_DECREE, N, NO_BALLOT, NO_DECREE, PRIEST};
pub use operators::init_node;
pub(crate) use operators::{blank, is_majority, max_vote_dec, owner, quiet, send, senders};
pub use step::step;
pub use types::{
    Event, EventCase, Int, LocalEvent, LocalEventCase, Message, MessageCase, Node, NodeOut, Set,
    Status, VoteSlot,
};
pub(crate) use utils::{at, at_mut, bit, bit_in, card, digit, narrow, witness};
