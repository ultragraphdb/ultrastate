// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 b8fc0042138627f939afdeba3af00caa0e0e7788de014a85e58a348b71f05986

//! The node, generated from `ElectionNode.tla`: its types, `step` and `init_node`. `no_std`, no
//! heap, no `unsafe`, and no implicit panic: a function is read through `at`, written through
//! `at_mut`, and every integer is stored as `Int` and computed in `i32`. The tests of the crate
//! that explores it hold `step` to the specification's `Step`.
//!
//! The crate holds the cluster of `ElectionCluster.tla` too: its state `ElectionCluster`, the
//! initial state `init`, the actions of a state, and the step `next`. The invariant `OneLeader` is
//! a method of the state. The checks decide `TypeOK`, which the crate does not.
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
pub use cluster::{Action, ElectionCluster, MessageSet};
pub use constants::{ID, LOCAL_EVENT, N, NO_VOTE};
pub use operators::init_node;
pub(crate) use operators::{is_majority, quiet, send};
pub use step::step;
pub use types::{
    Event, EventCase, Int, LocalEvent, LocalEventCase, Message, MessageCase, Node, NodeOut, Set,
};
pub(crate) use utils::{at, at_mut, bit, card, digit, narrow};
