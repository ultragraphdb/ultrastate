// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! TLA-core specifications read through bbcvc's `tla-rs`.
//!
//! A [`TlaModule`] is a specification parsed and resolved without a model configuration. A
//! [`TlaModel`] is one loaded under a configuration, with its constants bound and an evaluator; a
//! process holds one model, because `tla-rs` orders strings for the whole process.
//!
//! [`SubsetCheck`] refuses a module outside `TLA-core`, the executable subset an implementation
//! or cluster specification is written in, and names the construct and where it stands.
//! [`NodeTypes`] and [`ClusterTypes`] read a model's types: the node's record, its events and
//! messages, the cluster's variables, each domain with its bounds and its sentinel. They refuse
//! what they cannot type, but not every construct the subset check refuses.
//!
//! [`Obligations`] checks, before generation, that every arm of a node's `Step` evaluates,
//! keeps the node in `Node` and sends at most the outbox's capacity of messages in `Message`,
//! over every type-admitted state and every event of its tag.

mod errors;
mod types;
mod utils;

pub use errors::{LoadError, ObligationError, SubsetError};
pub use types::{
    ArmReport, ClusterTypes, ClusterVariable, EnumType, Field, FunctionType, IntDomain, Location,
    ModelConstant, NodeTypes, ObligationFailure, ObligationReport, ObligationSettings,
    ObligationSubject, Obligations, OperatorReport, RecordType, Refusal, Sentinel, SeqType,
    StepArm, SubsetCheck, TlaModel, TlaModule, TlaType, UnionType, Variant, Violation,
};
