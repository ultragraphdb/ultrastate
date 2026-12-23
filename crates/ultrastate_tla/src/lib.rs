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
//! [`SpecPaths`] are the folders of a specification, from the one file `config.path` that names
//! them.
//!
//! [`SubsetCheck`] refuses a module outside `TLA-core`, the executable subset an implementation
//! or cluster specification is written in, and names the construct and where it stands.
//! [`NodeTypes`] and [`ClusterTypes`] read a model's types: the node's record, its events and
//! messages, the cluster's variables, each domain with its bounds and its sentinel. They refuse
//! what they cannot type, but not every construct the subset check refuses. [`ClusterShape`]
//! reads a cluster specification's `Init`, `Next` and action in the shape `TLA-core` requires,
//! and refuses any other; [`MachineShape`] does the same for a single machine that states its
//! behaviour.
//!
//! [`Obligations`] checks, before generation, that every arm of a node's `Step` evaluates,
//! keeps the node in `Node` and sends at most the outbox's capacity of messages in `Message`,
//! over every type-admitted state and every event of its tag.
//! [`Obligations::visit_pairs`] passes each pair of node and event the check evaluates an arm
//! on, so that the generated `step` can be held to `Step` on them too, and
//! [`Obligations::classes`] gives an abstracted arm on every value of the fields it reads.
//!
//! [`Oracle`] evaluates a cluster specification on [`Value`]s, for the checks that hold a
//! generated core to it: `Step` and `InitNode` applied to values, the initial states and the
//! successors of a state under `Next`, and a [`StateSetComparison`] of a generated cluster's
//! states with those. [`ValueKey`] makes a value a hash key under `tla-rs`'s equality.
//!
//! [`StatePredicate`] is the truth of a definition, and of each conjunct of it alone, in a
//! state. [`ValueDomain`] numbers the values of a type.
//!
//! [`ModelCheck`] is `tla-rs`'s model check of a model, as TLC checks it: the invariants on
//! every reachable state and the properties the configuration names. It can show each state it
//! expands, with its successors, to an observer, which then need not compute them again.

mod errors;
mod types;
mod utils;

pub use errors::{LoadError, ObligationError, OracleError, SubsetError};
/// `tla-rs`'s values, which the oracle takes and returns.
pub use tla_tools_value::Value;
pub use types::{
    AdmittedPair, ArmClasses, ArmPairs, ArmReport, ClassOutcome, ClusterShape, ClusterTypes,
    ClusterVariable, EnumType, Field, FunctionType, IntDomain, IntSet, Location, MachineShape,
    ModelCheck, ModelConstant, ModelSizes, NodeSteps, NodeTypes, ObligationFailure,
    ObligationReport, ObligationSettings, ObligationSubject, Obligations, OperatorReport, Oracle,
    PairKind, PairVisit, RecordType, Refusal, Replacement, Sampler, Sentinel, SeqType, SpecPaths,
    StatePredicate, StateSetComparison, StepArm, SubsetCheck, TlaModel, TlaModule, TlaType,
    UnionType, ValueDomain, ValueKey, Variant, Violation,
};
pub use utils::tree::children;
