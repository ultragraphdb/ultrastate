// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 0708b73d7d8ec595c069b569ccc73a2dcadb33ade7632ac5ae5b40a35918ce50

//! The node, generated from `VsrReplica.tla`: its types, `step` and `init_node`. `no_std`, no heap,
//! no `unsafe`, and no implicit panic: a function is read through `at`, written through `at_mut`,
//! and every integer is stored as `Int` and computed in `i32`. The tests of the crate that explores
//! it hold `step` to the specification's `Step`.
//!
//! The crate holds the cluster of `VsrCluster.tla` too: its state `VsrCluster`, the initial state
//! `init`, the actions of a state, and the step `next`. The invariants `CommitInLog`,
//! `CommittedAgree`, `CommittedKept`, `CommittedSurvives` are methods of the state. The checks
//! decide `TypeOK`, which the crate does not.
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
pub use cluster::{Action, Commitment, CommitmentSeq1, MessageSet, VsrCluster};
pub use constants::{
    F, FIRST_FAULTY, LAST_FAULTY, LOCAL_EVENT, MAX_LOG, MAX_NONCE, MAX_OP, MAX_VIEW, N, NO_COMMIT,
    NO_NONCE, NO_VIEW, OP_NUM, REPLICA,
};
pub use operators::init_node;
pub(crate) use operators::{
    active, commit_point, d_v_c, is_primary, join, max, min, newly_committed_commitment_seq1, peer,
    primary, quiet, s_v_cs_message_seq2, send, settled, start_views_message_seq2,
};
pub use step::step;
pub use types::{
    Event, EventCase, Int, IntSeq1, LocalEvent, LocalEventCase, Message, MessageCase, MessageSeq2,
    Node, NodeOut, Set, Status,
};
pub(crate) use utils::{at, at_mut, bit, bit_in, card, digit, narrow, witness};
