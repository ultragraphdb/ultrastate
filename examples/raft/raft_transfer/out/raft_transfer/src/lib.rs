// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 6e0dcda8b7e3cdc89c222657de96127832bc21e2563312e4a68a966ebf44f2c4

//! The node, generated from `RaftTransfer.tla`: its types, `step` and `init_node`. `no_std`, no
//! heap, no `unsafe`, and no implicit panic: a function is read through `at`, written through
//! `at_mut`, and every integer is stored as `Int` and computed in `i32`. The tests of the crate
//! that explores it hold `step` to the specification's `Step`.
//!
//! The crate holds the cluster of `RaftTransferCluster.tla` too: its state `RaftTransferCluster`,
//! the initial state `init`, the actions of a state, and the step `next`. The invariants
//! `EndsWithItsTerm`, `StandsWhenReady` are methods of the state. The checks decide `TypeOK`, which
//! the crate does not.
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
pub use cluster::{Action, MessageSet, RaftTransferCluster, TermServerServerSet, TermServerSet};
pub use constants::{LOCAL_EVENT, MAX_TERM, N, NIL, SERVER};
pub use operators::init_node;
pub(crate) use operators::{quiet, send};
pub use step::step;
pub use types::{
    Event, EventCase, Int, LocalEvent, LocalEventCase, Message, MessageCase, Node, NodeOut, Set,
};
pub(crate) use utils::{at, at_mut, digit, narrow};
