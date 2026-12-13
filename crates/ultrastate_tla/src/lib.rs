// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! TLA-core specifications read through bbcvc's `tla-rs`.
//!
//! A [`TlaModule`] is a specification parsed and resolved under a model configuration. A
//! [`TlaModel`] adds the configuration's constants and an evaluator; a process holds one model,
//! because `tla-rs` orders strings for the whole process.
//!
//! [`SubsetCheck`] refuses a module outside `TLA-core`, the executable subset an implementation
//! or cluster specification is written in, and names the construct and where it stands.
//! [`NodeTypes`] and [`ClusterTypes`] read a checked model's types: the node's record, its events
//! and messages, the cluster's variables, each domain with its bounds and its sentinel.

mod errors;
mod types;
mod utils;

pub use errors::{LoadError, SubsetError};
pub use types::{
    ClusterTypes, ClusterVariable, EnumType, Field, FunctionType, IntDomain, Location,
    ModelConstant, NodeTypes, RecordType, Refusal, Sentinel, SubsetCheck, TlaModel, TlaModule,
    TlaType, UnionType, Variant,
};
