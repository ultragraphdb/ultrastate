// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The types of the crate.

mod actor_model;
mod actor_model_action;
mod actor_model_state;
#[cfg(all(unix, target_pointer_width = "64"))]
#[expect(
    unsafe_code,
    reason = "the arena: a global allocator over mapped regions"
)]
mod arena;
#[cfg(all(unix, target_pointer_width = "64"))]
mod arena_copy;
#[cfg(all(unix, target_pointer_width = "64"))]
#[expect(
    unsafe_code,
    reason = "the arena: a world copied and put back as bytes"
)]
mod arena_world;
mod asked;
mod bound;
mod bounds;
mod checker;
mod checker_builder;
mod chooser;
mod command;
mod decision;
mod dense_nat_map;
mod dense_nat_map_into_iter;
mod digester;
mod discovery_classification;
mod envelope;
mod expectation;
mod explore_report;
mod fairness;
mod fault;
mod hashable_hash_map;
mod hashable_hash_set;
mod id;
mod kind;
mod linearizability_tester;
mod lossy_network;
mod network;
mod network_deliverable_iter;
mod network_iter;
mod no_observer;
mod no_visitor;
mod orl_actor;
mod orl_msg;
mod orl_state;
mod orl_storage;
mod orl_timer;
mod out;
mod path;
mod path_recorder;
mod prng;
mod property;
mod random_choices;
mod receipt;
mod register;
mod register_actor;
mod register_actor_state;
mod register_msg;
mod register_op;
mod register_ret;
mod replayed;
mod report_discovery;
mod rewrite_plan;
mod script;
mod seen;
mod sequential_consistency_tester;
mod state_recorder;
mod stepped;
mod strength;
mod timers;
mod vec_op;
mod vec_ret;
mod vector_clock;
mod wo_register;
mod wo_register_actor;
mod wo_register_actor_state;
mod wo_register_msg;
mod wo_register_op;
mod wo_register_ret;
mod write_reporter;

pub use actor_model::{ActorBoundary, ActorModel, RecordMsg};
pub use actor_model_action::ActorModelAction;
pub use actor_model_state::ActorModelState;
#[cfg(all(unix, target_pointer_width = "64"))]
pub use arena::Arena;
#[cfg(all(unix, target_pointer_width = "64"))]
pub(crate) use arena_copy::ArenaCopy;
#[cfg(all(unix, target_pointer_width = "64"))]
pub(crate) use arena_world::ArenaWorld;
pub use asked::Asked;
pub use bound::Bound;
pub use bounds::Bounds;
pub use checker::Checker;
pub use checker_builder::CheckerBuilder;
pub(crate) use checker_builder::Representation;
pub use chooser::Chooser;
pub use command::Command;
pub use decision::Decision;
pub use dense_nat_map::DenseNatMap;
pub use dense_nat_map_into_iter::DenseNatMapIntoIter;
pub use digester::Digester;
pub use discovery_classification::DiscoveryClassification;
pub use envelope::Envelope;
pub use expectation::Expectation;
pub use explore_report::ExploreReport;
pub use fairness::{ActionClass, Fairness};
pub use fault::Fault;
pub use hashable_hash_map::HashableHashMap;
pub use hashable_hash_set::HashableHashSet;
pub use id::Id;
pub use kind::Kind;
pub use linearizability_tester::LinearizabilityTester;
pub use lossy_network::LossyNetwork;
pub use network::Network;
pub use network_deliverable_iter::NetworkDeliverableIter;
pub use network_iter::NetworkIter;
pub use no_observer::NoObserver;
pub use no_visitor::NoVisitor;
pub use orl_actor::OrlActor;
pub use orl_msg::{OrlMsg, Sequencer};
pub use orl_state::OrlState;
pub use orl_storage::OrlStorage;
pub use orl_timer::OrlTimer;
pub use out::{ActorCommand, Out};
pub use path::Path;
pub use path_recorder::PathRecorder;
pub use prng::Prng;
pub use property::{Condition, Property};
pub use random_choices::RandomChoices;
pub use receipt::Receipt;
pub use register::Register;
pub use register_actor::RegisterActor;
pub use register_actor_state::RegisterActorState;
pub use register_msg::RegisterMsg;
pub use register_op::RegisterOp;
pub use register_ret::RegisterRet;
pub use replayed::Replayed;
pub use report_discovery::ReportDiscovery;
pub use rewrite_plan::RewritePlan;
pub use script::Script;
pub use seen::{Seen, SEEN_MOST};
pub use sequential_consistency_tester::SequentialConsistencyTester;
pub use state_recorder::StateRecorder;
pub use stepped::Stepped;
pub use strength::Strength;
pub use timers::Timers;
pub use vec_op::VecOp;
pub use vec_ret::VecRet;
pub use vector_clock::VectorClock;
pub use wo_register::WORegister;
pub use wo_register_actor::WORegisterActor;
pub use wo_register_actor_state::WORegisterActorState;
pub use wo_register_msg::WORegisterMsg;
pub use wo_register_op::WORegisterOp;
pub use wo_register_ret::WORegisterRet;
pub use write_reporter::WriteReporter;
