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
//! A world of real code, a [`Scenario`], is explored on one world, kept in
//! the [`Arena`] ([`explore`]), cloned ([`explore_cloned`]) or replayed
//! ([`explore_replayed`]): every answer to every random decision its
//! [`Chooser`] is asked, within its [`Bounds`], states merged by a digest
//! and each first merge audited. A failure gives
//! the shortest list of answers, which [`replay`] replays as an ordinary
//! test; [`side_by_side`] runs several explorations, one to a core.
//!
//! The crate is a port of stateright 0.31, with the techniques of
//! longshore's explorer; README.md says what it keeps, what it drops and
//! what it changes.

#![deny(unsafe_code)]

mod errors;
mod extensions;
mod traits;
mod types;
mod utils;

pub use errors::{ExploreError, SweepError};
pub use traits::{
    Actor, CheckerVisitor, ConsistencyTester, Digest, ExpansionObserver, KeptInArena, Model,
    Reporter, Representative, Rewrite, Scenario, SequentialSpec,
};
#[cfg(all(unix, target_pointer_width = "64"))]
pub use types::Arena;
pub use types::{
    ActionClass, ActorBoundary, ActorCommand, ActorModel, ActorModelAction, ActorModelState, Asked,
    Bound, Bounds, Checker, CheckerBuilder, Chooser, Command, Condition, Decision, DenseNatMap,
    DenseNatMapIntoIter, Digester, DiscoveryClassification, Envelope, Expectation, ExploreReport,
    Fairness, Fault, HashableHashMap, HashableHashSet, Id, Kept, Kind, LinearizabilityTester,
    LossyNetwork, Network, NetworkDeliverableIter, NetworkIter, NoObserver, NoVisitor, OrlActor,
    OrlMsg, OrlState, OrlStorage, OrlTimer, Out, Path, PathRecorder, Prng, Property, RandomChoices,
    Receipt, RecordMsg, Register, RegisterActor, RegisterActorState, RegisterMsg, RegisterOp,
    RegisterRet, Replayed, ReportDiscovery, RewritePlan, Script, Seen, Sequencer,
    SequentialConsistencyTester, StateRecorder, Stepped, Strength, Timers, VecOp, VecRet,
    VectorClock, WORegister, WORegisterActor, WORegisterActorState, WORegisterMsg, WORegisterOp,
    WORegisterRet, WriteReporter, SEEN_MOST,
};
pub use utils::explore::{explore, explore_cloned, explore_replayed};
pub use utils::model_fns::{majority, model_peers, model_timeout, peer_ids};
pub use utils::no_op::{is_no_op, is_no_op_with_timer};
pub use utils::replay::replay;
pub use utils::side_by_side::{side_by_side, side_by_side_on};
pub use utils::world_fns::{NO_CYCLE, PANICKED, SETTLED};
