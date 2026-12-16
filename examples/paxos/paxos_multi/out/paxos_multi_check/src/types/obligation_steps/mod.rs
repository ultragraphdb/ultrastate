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
// Content:    sha256 0fd8beb64c79228d670f1dfda24f53260cebb02705a124b75e7cedc4434e31d4

//! The type `ObligationSteps`.

use std::fmt::Debug;
use std::sync::atomic::{AtomicU64, Ordering};

use paxos_multi::{step, Event, Node};
use ultrastate_tla::{
    AdmittedPair, ArmPairs, ObligationSettings, Obligations, Oracle, OracleError, PairKind, Value,
    ValueKey,
};

use crate::{Alpha, CheckError, Decode};

/// Step agreement on the pairs the obligations admit: each pair of node and event on which
/// `ultrastate_tla`'s obligations, with the settings of [`ObligationSteps::settings`], evaluate
/// an arm of `Step` (`Obligations::visit_pairs`). Each pair is decoded into the core's `Node`
/// and `Event`, α of the decoded values must give the pair back, and the generated `step` and
/// `tla-rs`'s `Step` must agree through α on the next state and the outbox. The check stops at
/// the first failure.
/// No pair is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationSteps {
    arms: Vec<ArmPairs>,
    checked: u64,
    agreeing: u64,
    failure: Option<String>,
}

impl ObligationSteps {
    /// The obligations' settings, on `threads` threads: the defaults, with the budget of
    /// evaluations a check `gen` checked the core with.
    #[must_use]
    pub fn settings(threads: usize) -> ObligationSettings {
        ObligationSettings::new()
            .with_budget(700_000_000)
            .with_threads(threads)
    }

    /// Runs the check through `oracle`, on `threads` threads.
    ///
    /// # Errors
    /// [`CheckError::Obligations`] when the obligations of the oracle's model cannot be read,
    /// or an arm fits none of their checks.
    pub fn run(oracle: &Oracle, threads: usize) -> Result<Self, CheckError> {
        let obligations = Obligations::new(oracle.model(), Self::settings(threads))?;
        let (checked, agreeing) = (AtomicU64::new(0), AtomicU64::new(0));
        let visit = obligations.visit_pairs(|pair| match compare(oracle, pair, &checked) {
            Ok(None) => {
                let _: u64 = agreeing.fetch_add(1, Ordering::Relaxed);
                None
            }
            Ok(Some(failure)) | Err(failure) => Some(failure),
        })?;
        Ok(Self {
            arms: visit.arms().to_vec(),
            checked: checked.into_inner(),
            agreeing: agreeing.into_inner(),
            failure: visit.into_failure(),
        })
    }

    /// The pairs each arm admits, in `Step`'s order; after a failure, the arms up to its own.
    #[must_use]
    pub fn arms(&self) -> &[ArmPairs] {
        &self.arms
    }

    /// The pairs the arms admit.
    #[must_use]
    pub fn admitted(&self) -> u64 {
        self.arms.iter().map(ArmPairs::admitted).sum()
    }

    /// The pairs on which both results were compared.
    #[must_use]
    pub fn checked(&self) -> u64 {
        self.checked
    }

    /// The pairs on which `step` and `Step` agree.
    #[must_use]
    pub fn agreeing(&self) -> u64 {
        self.agreeing
    }

    /// The first failure, if any: a disagreement, a pair that does not decode or that α does not
    /// give back, or an evaluation that failed.
    #[must_use]
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
}

/// `None` when `step` and `Step` agree on `pair`, else the disagreement; counted in `checked`
/// once both results are known.
///
/// # Errors
/// The failure, naming the pair, when it does not decode, α does not give it back, or an
/// evaluation fails.
fn compare(
    oracle: &Oracle,
    pair: &AdmittedPair<'_>,
    checked: &AtomicU64,
) -> Result<Option<String>, String> {
    let named = |failure: String| format!("{failure}\n{}", describe(pair));
    let node: Node = decode(oracle, pair.node()).map_err(named)?;
    let event: Event = decode(oracle, pair.event()).map_err(named)?;
    let failed = |error: OracleError| named(format!("the oracle failed: {error}"));
    let spec = oracle.step(pair.node(), pair.event()).map_err(failed)?;
    let generated = step(node, event).alpha(oracle).map_err(failed)?;
    let _: u64 = checked.fetch_add(1, Ordering::Relaxed);
    if same(&generated, &spec).map_err(failed)? {
        return Ok(None);
    }
    Ok(Some(format!(
        "step and Step disagree\n{}\nnode: {node:?}\n  as {}\nevent: {event:?}\n  as \
         {}\ngenerated: {generated}\ntla-rs: {spec}",
        describe(pair),
        pair.node(),
        pair.event()
    )))
}

/// The value of `T` whose α is `value`, once α of it gives `value` back.
///
/// # Errors
/// The failure, naming the value, when it does not decode or α of the decoded value differs.
fn decode<T: Decode + Alpha + Debug>(oracle: &Oracle, value: &Value) -> Result<T, String> {
    let decoded =
        T::decode(value).map_err(|error| format!("a pair that does not decode: {error}"))?;
    let failed = |error: OracleError| format!("α failed on {decoded:?}: {error}");
    let back = decoded.alpha(oracle).map_err(failed)?;
    if same(&back, value).map_err(failed)? {
        return Ok(decoded);
    }
    Err(format!(
        "decode is not the inverse of α\nvalue: {value}\ndecoded: {decoded:?}\nα of it: {back}"
    ))
}

/// Whether `a` and `b` are equal by `tla-rs`'s equality.
fn same(a: &Value, b: &Value) -> Result<bool, OracleError> {
    Ok(ValueKey::new(a.clone())? == ValueKey::new(b.clone())?)
}

/// The arm `pair` belongs to, and its kind.
fn describe(pair: &AdmittedPair<'_>) -> String {
    let kind = match pair.kind() {
        PairKind::Exact => "exact",
        PairKind::Represented => "represented",
        PairKind::Sampled => "sampled",
    };
    format!("arm: {} ({kind})", pair.arm())
}
