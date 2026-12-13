// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 09:31:36 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 8ea796b6736b, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Command:    gen --multiple_out_files --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 a61d468309af4567defbeb0a71046a6e097528bb7337e6313f16b0c7004366bc

//! The Synod priest of *The Part-Time Parliament*, generated from `SynodPriest.tla`: its types,
//! `step` and `init_node`. `no_std`, no heap, no `unsafe`, and no implicit panic: a function is
//! read through `at`, written through `get_mut`, and every integer is stored as `Int` and computed
//! in `i32`. The tests of the crate that explores it hold `step` to the specification's `Step`.
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::indexing_slicing,
    clippy::as_conversions,
    clippy::cast_possible_truncation
)]

mod constants;
mod operators;
mod step;
mod types;
mod utils;
pub use constants::{BALLOT, LOCAL_EVENT, MAX_BALLOT, MAX_DECREE, N, NO_BALLOT, NO_DECREE, PRIEST};
pub use operators::init_node;
pub(crate) use operators::{blank, is_majority, max_vote_dec, owner, quiet, send, senders};
pub use step::step;
pub use types::{Event, Int, LocalEvent, Message, Node, NodeOut, Set, Status, VoteSlot};
pub(crate) use utils::{at, bit, bit_in, card, digit, narrow, witness};
