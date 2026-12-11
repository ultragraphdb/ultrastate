// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An explorer of a model's states, exhaustive by construction.
//!
//! A [`Model`] gives its initial states, the actions each state offers and
//! the state each action leads to, and the [`Property`]s to check.
//! [`Model::checker`] gives a [`CheckerBuilder`]; a run started from it
//! ([`CheckerBuilder::spawn_bfs`], [`CheckerBuilder::spawn_dfs`]) visits
//! every state reachable within the model's boundary, or ends at a
//! [`Bound`] it was given and says so: [`Checker::outcome`] returns a
//! [`Receipt`] of the states visited, the events offered and the steps
//! taken, or [`SweepError::Bounded`] naming the bound. No run ends because
//! each property has a discovery.
//!
//! Actor systems are modelled with [`Actor`] and [`ActorModel`] over a
//! [`Network`] that may lose, duplicate and reorder messages; their
//! histories are checked against a [`SequentialSpec`] by a
//! [`ConsistencyTester`].
//!
//! The crate is a port of stateright 0.31; README.md says what it keeps,
//! what it drops and what it changes.

mod errors;
mod extensions;
mod traits;
mod types;
mod utils;

pub use errors::SweepError;
pub use traits::{
    Actor, CheckerVisitor, ConsistencyTester, Model, Reporter, Representative, Rewrite,
    SequentialSpec,
};
pub use types::{
    ActorBoundary, ActorCommand, ActorModel, ActorModelAction, ActorModelState, Bound, Checker,
    CheckerBuilder, Command, Condition, DenseNatMap, DenseNatMapIntoIter, DiscoveryClassification,
    Envelope, Expectation, HashableHashMap, HashableHashSet, Id, LinearizabilityTester,
    LossyNetwork, Network, NetworkDeliverableIter, NetworkIter, NoVisitor, OrlActor, OrlMsg,
    OrlState, OrlStorage, OrlTimer, Out, Path, PathRecorder, Property, RandomChoices, Receipt,
    RecordMsg, Register, RegisterActor, RegisterActorState, RegisterMsg, RegisterOp, RegisterRet,
    ReportDiscovery, RewritePlan, Sequencer, SequentialConsistencyTester, StateRecorder, Timers,
    VecOp, VecRet, VectorClock, WORegister, WORegisterActor, WORegisterActorState, WORegisterMsg,
    WORegisterOp, WORegisterRet, WriteReporter,
};
pub use utils::model_fns::{majority, model_peers, model_timeout, peer_ids};
pub use utils::no_op::{is_no_op, is_no_op_with_timer};
