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
// Content:    sha256 3aeadb3a242c2bc84866c6fd134cd853d995198e22a927fc04e2a6cc7e0653f8

//! Successor sets as the observer of `tla-rs`'s search.

use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::sync::Arc;

use dashmap::Entry;
use raft_sessions::RaftSessionsCluster;
use ultrastate_sweep::Model;
use ultrastate_tla::{OracleError, Value, ValueKey};

use super::edges::Reached;
use super::{show, SuccessorSets};
use crate::{AlphaState, RaftSessionsClusterModel};

impl SuccessorSets {
    /// Starts from the initial states `init`: compares them through α with those of `Init`, and
    /// keeps each until the search expands it.
    pub fn start(&self, init: &[RaftSessionsCluster]) {
        self.check_init(init);
        for state in init {
            let key = (state.alpha_state(&self.shared.oracle)).and_then(|a| ValueKey::of_state(&a));
            match key {
                Ok(key) => self.reach(state, &key),
                Err(error) => self.fail(format!("the oracle failed on an initial state: {error}")),
            }
        }
    }

    /// Compares `successors`, which the search computed of `state`, with those of the generated
    /// state whose α is `state`, unless a disagreement was found. That state is an initial one or
    /// a successor of a state compared before, so the states compared are the generated
    /// cluster's reachable ones, as long as every comparison agrees. A state shown again, as
    /// `tla-rs` does when it searches again after a failure, is not compared again.
    pub fn searched(&self, state: &Arc<[Value]>, successors: &[Arc<[Value]>]) {
        if self.failure().is_some() {
            return;
        }
        if let Err(error) = self.expand(state, successors) {
            self.fail(format!(
                "the oracle failed on the state {}: {error}",
                show(state)
            ));
        }
    }

    /// Compares the successors of `state` and keeps the generated ones.
    fn expand(&self, state: &Arc<[Value]>, spec: &[Arc<[Value]>]) -> Result<(), OracleError> {
        let key = ValueKey::of_state(state)?;
        let generated = match self.shared.reached.get_mut(&key.fingerprint()) {
            Some(mut reached) => match reached.state.take() {
                Some(generated) => generated,
                None => return Ok(()),
            },
            None => {
                self.fail(format!("no generated state reached is {}", show(state)));
                return Ok(());
            }
        };
        let alpha = generated.alpha_state(&self.shared.oracle)?;
        if ValueKey::of_state(&alpha)? != key {
            let shown = show(&alpha);
            self.fail(format!(
                "two states share a fingerprint: {shown}\n  and {}",
                show(state)
            ));
            return Ok(());
        }
        if !self.gives_back(&generated, &alpha) {
            return Ok(());
        }
        let mut actions = Vec::new();
        RaftSessionsClusterModel::default().actions(&generated, &mut actions);
        for (next, next_key) in self.judge((&generated, &alpha), &actions, spec)? {
            self.reach(&next, &next_key);
        }
        Ok(())
    }

    /// Keeps `state`, whose α has the key `key`, until the search expands it. Another state
    /// kept under the key is a failure: α maps both to one value, or their fingerprints
    /// collide.
    fn reach(&self, state: &RaftSessionsCluster, key: &ValueKey) {
        let hash = BuildHasherDefault::<DefaultHasher>::default().hash_one(state);
        match self.shared.reached.entry(key.fingerprint()) {
            Entry::Vacant(place) => {
                let reached = Reached {
                    hash,
                    state: Some(Box::new(*state)),
                };
                drop(place.insert(reached));
            }
            Entry::Occupied(place) if place.get().hash == hash => {}
            Entry::Occupied(_) => self.fail(format!(
                "the state {state:?}\n  as {}\nshares its fingerprint with another state",
                key.value()
            )),
        }
    }
}
