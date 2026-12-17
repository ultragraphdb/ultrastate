// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 e001327843621d1c2431c5e9e98b910e838ad99f96bd3f0f4a1ff45ddacb119c

//! The node, generated from `RaftReads.tla`: its types, `step` and `init_node`. `no_std`, no heap,
//! no `unsafe`, and no implicit panic: a function is read through `at`, written through `at_mut`,
//! and every integer is stored as `Int` and computed in `i32`. The tests of the crate that explores
//! it hold `step` to the specification's `Step`.
//!
//! The crate holds the cluster of `RaftReadsCluster.tla` too: its state `RaftReadsCluster`, the
//! initial state `init`, the actions of a state, and the step `next`. The invariants
//! `MajorityWasStillThere`, `EndsWithItsTerm` are methods of the state. The checks decide `TypeOK`,
//! which the crate does not.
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
    Action, MessageSet, RaftReadsCluster, ServerTermReadServerSet, ServerTermReadSet,
};
pub use constants::{LOCAL_EVENT, MAX_INDEX, MAX_READ, MAX_TERM, N, READ, SERVER, TERM};
pub use operators::init_node;
pub(crate) use operators::{confirm, is_majority, other, quiet, send};
pub use step::step;
pub use types::{
    Event, EventCase, Int, LocalEvent, LocalEventCase, Message, MessageCase, MessageSeq2, Node,
    NodeOut, Set,
};
pub(crate) use utils::{at, at_mut, bit, card, digit, narrow};
