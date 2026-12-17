// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 b12ea723a561d2b40d934ad70228cdc07e39a34fffad1586d7f304398667b23c

//! The node, generated from `RaftSessions.tla`: its types, `step` and `init_node`. `no_std`, no
//! heap, no `unsafe`, and no implicit panic: a function is read through `at`, written through
//! `at_mut`, and every integer is stored as `Int` and computed in `i32`. The tests of the crate
//! that explores it hold `step` to the specification's `Step`.
//!
//! The crate holds the cluster of `RaftSessionsCluster.tla` too: its state `RaftSessionsCluster`,
//! the initial state `init`, the actions of a state, and the step `next`. The invariants
//! `RunsOnce`, `SameEffect`, `NothingLost` are methods of the state. The checks decide `TypeOK`,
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
pub use cluster::{Action, Command, CommandSeq2, MessageSet, RaftSessionsCluster};
pub use constants::{
    CLIENT, DOM, DOM_2, LOCAL_EVENT, MAX_CLIENT, MAX_INDEX, MAX_SERIAL, N, SERVER,
};
pub use operators::init_node;
pub(crate) use operators::{quiet, send};
pub use step::step;
pub use types::{
    Event, EventCase, Int, LocalEvent, LocalEventCase, Message, MessageCase, Node, NodeOut, Set,
};
pub(crate) use utils::{at, at_mut, bit, bits, digit, narrow};
