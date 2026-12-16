// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 d76fd94a44e49f55d2c5319df90cbfa5f51efb76a466837597315a966fdcd482

//! The type `SuccessorSets`.

mod edges;
mod successor_sets_observer;

use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

use paxos_multi::{Action, ParliamentCluster};
use ultrastate_tla::{Oracle, OracleError, StateSetComparison, Value};

use crate::{AlphaState, EdgeCounts};

use self::edges::Edges;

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
    pub fn check_init(&self, init: &[ParliamentCluster]) {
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
    pub fn check(&self, state: &ParliamentCluster, actions: &[Action]) {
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
    fn compare(&self, state: &ParliamentCluster, actions: &[Action]) -> Result<(), OracleError> {
        let oracle = &self.shared.oracle;
        let next: Vec<ParliamentCluster> = actions.iter().filter_map(|a| state.next(*a)).collect();
        let distinct: HashSet<&ParliamentCluster> = next.iter().collect();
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
