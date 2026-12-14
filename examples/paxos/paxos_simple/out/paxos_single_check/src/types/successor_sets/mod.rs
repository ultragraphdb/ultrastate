// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 07:59:12 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 98f72e72df93, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 59571971b49de498d011c2590fb05c1837fa80d087bdd8338b3d8afdb3a5f1d5

//! The type `SuccessorSets`.

mod successor_sets_observer;

use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use paxos_single::{Action, SynodCluster};
use ultrastate_tla::{Oracle, OracleError, StateSetComparison, Value};

use crate::{AlphaState, EdgeCounts};

/// Equal successor sets: for each state it is given with its actions, α's inverse gives the
/// state back from α of it, and the successors `next` computes, through α, equal as a set of
/// values `tla-rs`'s successors under `Next` of α of the state. As the observer of an
/// exploration it is given every state expanded.
///
/// It counts the states and the successors on each side, and keeps the first disagreement,
/// naming the state and the side with the extra successor; after it, no state is compared.
/// Clones share the counts: one observes the exploration, another reads them after.
#[derive(Clone)]
pub struct SuccessorSets {
    shared: Arc<Edges>,
}

/// The oracle, the counts, in the order of [`EdgeCounts`], and the first disagreement.
struct Edges {
    oracle: Oracle,
    counts: [AtomicUsize; 5],
    failure: Mutex<Option<String>>,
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
            }),
        }
    }

    /// Compares the initial states `init` through α with those of `Init`.
    pub fn check_init(&self, init: &[SynodCluster]) {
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
    pub fn check(&self, state: &SynodCluster, actions: &[Action]) {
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

    /// Compares the successors of `state` by `actions`, counts them, and keeps a disagreement.
    fn compare(&self, state: &SynodCluster, actions: &[Action]) -> Result<(), OracleError> {
        let oracle = &self.shared.oracle;
        let next: Vec<SynodCluster> = actions.iter().filter_map(|a| state.next(*a)).collect();
        let distinct: HashSet<&SynodCluster> = next.iter().collect();
        let generated = distinct
            .into_iter()
            .map(|s| s.alpha_state(oracle))
            .collect::<Result<Vec<_>, _>>()?;
        let alpha = state.alpha_state(oracle)?;
        match state.state_decoded_from(&alpha) {
            Ok(true) => {}
            Ok(false) => {
                let what = format!("decoding α of the state {state:?}\n  as {}", show(&alpha));
                self.fail(format!("{what}\ngives another state"));
                return Ok(());
            }
            Err(error) => {
                self.fail(format!("α of the state {state:?} does not decode: {error}"));
                return Ok(());
            }
        }
        let c = oracle.compare_successors(&alpha, &generated)?;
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
        if !c.agrees() {
            let what = format!("the successors of {state:?}\n  as {}\ndiffer", show(&alpha));
            self.fail(describe(&what, &c));
        }
        Ok(())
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
