// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:50 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     04b8e772c7e5 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 5fc54b973cface91cefec70d9bef1809b8b68021526b0bf4120b4931d60f03bd

//! The node, generated from `RaftServer.tla`: its types, `step` and `init_node`. `no_std`, no heap,
//! no `unsafe`, and no implicit panic: a function is read through `at`, written through `at_mut`,
//! and every integer is stored as `Int` and computed in `i32`. The tests of the crate that explores
//! it hold `step` to the specification's `Step`.
//!
//! The crate holds the cluster of `RaftCluster.tla` too: its state `RaftCluster`, the initial state
//! `init`, the actions of a state, and the step `next`. The invariants `ElectionSafety`,
//! `LogMatching`, `LeaderCompleteness`, `AppliedCommitted`, `StateMachineSafety` are methods of the
//! state. The checks decide `TypeOK`, `LeaderAppendOnly`, which the crate does not.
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
pub use cluster::{
    Action, IndexTermTermValueSet, IndexTermValueSet, MessageSet, RaftCluster,
    TermIndexTermValueSet, TermServerSet,
};
pub use constants::{INDEX, LOCAL_EVENT, MAX_LOG, MAX_TERM, MAX_VALUE, N, NIL, SERVER};
pub use operators::init_node;
pub(crate) use operators::{
    advance_commit, append_entries_response, follow, inherits_term_index_term_value_set, lead,
    matches, merge, newly_applied_index_term_value_set, newly_committed_index_term_term_value_set,
    other, promote, quiet, request_vote, send, up_to_date, update_term,
};
pub use step::step;
pub use types::{
    Entry, EntrySeq1, EntrySeq2, Event, EventCase, Int, LocalEvent, LocalEventCase, Message,
    MessageCase, MessageSeq2, Node, NodeOut, Role, Set,
};
pub(crate) use utils::{at, at_mut, bit, bits, card, digit, narrow, witness};
