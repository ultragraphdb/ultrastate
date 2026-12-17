// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 491601206a0c25ab12c8ebb0c6452c3abff61645a24ee22475b5bcfcb2cfd25c

//! The type `SuccessorSets`.

mod edges;
mod successor_sets_observer;
mod successor_sets_search;

use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

use dashmap::DashMap;
use raft_reads::{Action, RaftReadsCluster};
use ultrastate_tla::{Oracle, OracleError, StateSetComparison, Value, ValueKey};

use crate::{AlphaState, EdgeCounts};

use self::edges::Edges;

/// Equal successor sets: for each state it is given with its actions, α's inverse gives the
/// state back from α of it, and the successors `next` computes, through α, equal as a set of
/// values `tla-rs`'s successors under `Next` of α of the state. As the observer of an
/// exploration it is given every state expanded; in `tla-rs`'s search, every state the search
/// expands, with the successors the search computed.
///
/// It counts the states and the successors on each side, and keeps the first disagreement,
/// naming the state and the side with the extra successor; after it, no state is compared.
/// Clones share the counts: one observes the exploration, another reads them after.
#[derive(Clone)]
pub struct SuccessorSets {
    shared: Arc<Edges>,
}

impl SuccessorSets {
    /// Successor sets through `oracle`, with no state compared.
    #[must_use]
    pub fn new(oracle: Oracle) -> Self {
        Self {
            shared: Arc::new(Edges {
                oracle,
                counts: Default::default(),
                failure: Mutex::new(None),
                reached: DashMap::new(),
            }),
        }
    }

    /// Compares the initial states `init` through α with those of `Init`.
    pub fn check_init(&self, init: &[RaftReadsCluster]) {
        let oracle = &self.shared.oracle;
        let compared = init
            .iter()
            .map(|s| s.alpha_state(oracle))
            .collect::<Result<Vec<_>, _>>()
            .and_then(|states| oracle.compare_init(&states));
        match compared {
            Ok(c) if c.agrees() => {}
            Ok(c) => self.fail(describe("the initial states differ", &c)),
            Err(error) => self.fail(format!("the oracle failed on the initial states: {error}")),
        }
    }

    /// Compares the successors of `state` by `actions` with `tla-rs`'s, unless a disagreement
    /// was found.
    pub fn check(&self, state: &RaftReadsCluster, actions: &[Action]) {
        if self.failure().is_some() {
            return;
        }
        if let Err(error) = self.compare(state, actions) {
            self.fail(format!("the oracle failed on the state {state:?}: {error}"));
        }
    }

    /// The counts so far.
    #[must_use]
    pub fn counts(&self) -> EdgeCounts {
        let [states, generated, generated_distinct, spec, spec_distinct] = self
            .shared
            .counts
            .each_ref()
            .map(|c| c.load(Ordering::Relaxed));
        EdgeCounts::new(
            states,
            (generated, generated_distinct),
            (spec, spec_distinct),
        )
    }

    /// The first disagreement, if any.
    #[must_use]
    pub fn failure(&self) -> Option<String> {
        self.shared
            .failure
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Compares the successors of `state` by `actions` with those the oracle computes.
    fn compare(&self, state: &RaftReadsCluster, actions: &[Action]) -> Result<(), OracleError> {
        let alpha = state.alpha_state(&self.shared.oracle)?;
        if self.gives_back(state, &alpha) {
            let spec = self.shared.oracle.successors(&alpha)?;
            let _: Vec<(RaftReadsCluster, ValueKey)> =
                self.judge((state, &alpha), actions, &spec)?;
        }
        Ok(())
    }

    /// Whether α's inverse gives `state` back from `alpha`, α of it; else keeps the failure.
    fn gives_back(&self, state: &RaftReadsCluster, alpha: &[Value]) -> bool {
        match state.state_decoded_from(alpha) {
            Ok(true) => return true,
            Ok(false) => {
                let what = format!("decoding α of the state {state:?}\n  as {}", show(alpha));
                self.fail(format!("{what}\ngives another state"));
            }
            Err(error) => {
                self.fail(format!("α of the state {state:?} does not decode: {error}"));
            }
        }
        false
    }

    /// Compares the successors of `state`, whose α is `alpha`, by `actions` with `spec`, those
    /// of `tla-rs`, counts both, and keeps a disagreement. Returns the distinct generated
    /// successors, each with the key of its α; none after a disagreement.
    fn judge(
        &self,
        (state, alpha): (&RaftReadsCluster, &[Value]),
        actions: &[Action],
        spec: &[Arc<[Value]>],
    ) -> Result<Vec<(RaftReadsCluster, ValueKey)>, OracleError> {
        let next: Vec<RaftReadsCluster> = actions.iter().filter_map(|a| state.next(*a)).collect();
        let distinct: HashSet<&RaftReadsCluster> = next.iter().collect();
        let (mut states, mut keys) = (Vec::new(), Vec::new());
        for successor in distinct {
            states.push(*successor);
            keys.push(ValueKey::of_state(
                &successor.alpha_state(&self.shared.oracle)?,
            )?);
        }
        let spec = spec
            .iter()
            .map(ValueKey::of_state)
            .collect::<Result<Vec<_>, _>>()?;
        let c = StateSetComparison::of_keys(&keys, &spec);
        let found = [
            1,
            next.len(),
            c.generated_distinct(),
            c.spec(),
            c.spec_distinct(),
        ];
        for (count, n) in self.shared.counts.iter().zip(found) {
            let _: usize = count.fetch_add(n, Ordering::Relaxed);
        }
        if c.agrees() {
            return Ok(states.into_iter().zip(keys).collect());
        }
        let what = format!("the successors of {state:?}\n  as {}\ndiffer", show(alpha));
        self.fail(describe(&what, &c));
        Ok(Vec::new())
    }

    /// Keeps `disagreement` unless one is kept.
    fn fail(&self, disagreement: String) {
        let mut kept = self
            .shared
            .failure
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if kept.is_none() {
            *kept = Some(disagreement);
        }
    }
}

/// `what`, then the states only the generated cluster has and those only `tla-rs` has.
fn describe(what: &str, c: &StateSetComparison) -> String {
    let mut out = what.to_owned();
    for (side, states) in [
        ("the generated cluster", c.only_generated()),
        ("tla-rs", c.only_spec()),
    ] {
        for s in states {
            out.push_str(&format!("\nonly {side} has {}", show(s)));
        }
    }
    out
}

/// A state as `<<v1, v2, ...>>`, one value per variable.
fn show(state: &[Value]) -> String {
    let values: Vec<String> = state.iter().map(ToString::to_string).collect();
    format!("<<{}>>", values.join(", "))
}
