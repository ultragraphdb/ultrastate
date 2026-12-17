// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 00:24:28 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 d6235050fc376f5014d9550669c93a16c359fd2f86b990a8a86485840f233ecc

//! The type `ObligationSteps`.

mod obligation_steps_classes;
mod pair_worker;

use std::fmt::Debug;
use std::sync::atomic::{AtomicU64, Ordering};

use paxos_multi::{step, Event, Node, NodeOut};
use ultrastate_tla::{
    AdmittedPair, ArmPairs, ObligationSettings, Obligations, Oracle, OracleError, PairKind, Value,
};

use crate::{Alpha, CheckError, Decode, StepReads};
use obligation_steps_classes::compare_classes;
use pair_worker::PairWorker;

/// Step agreement on the pairs the obligations admit: each pair of node and event on which
/// `ultrastate_tla`'s obligations, with the settings of [`ObligationSteps::settings`], evaluate
/// an arm of `Step` (`Obligations::visit_pairs`). Each pair is decoded into the core's `Node`
/// and `Event`, α of the decoded values must give the pair back, and the generated `step` must
/// give the Rust value whose α is what `tla-rs`'s `Step` gives. An arm whose calls the
/// obligations abstract is compared, besides, on every value of the fields it reads. A node is
/// decoded once for its events in a row, an event once for its nodes, and α of a result once for
/// each node.
///
/// With [`StepReads`], the pairs decide agreement on every node of `Node` and every event of
/// `Event`: docs/PROOF_TRANSFER.md gives the argument. The check stops at the first failure. No
/// pair is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationSteps {
    arms: Vec<ArmPairs>,
    checked: u64,
    agreeing: u64,
    failure: Option<String>,
    reads: StepReads,
    /// The pairs of the abstracted arms compared on every value of the fields read, by arm.
    classes: Vec<u64>,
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
        let reads = StepReads::run(&obligations)?;
        let (checked, agreeing) = (AtomicU64::new(0), AtomicU64::new(0));
        let worker = || PairWorker::new(oracle);
        let visit = obligations.visit_pairs_by(worker, |worker, pair| {
            if worker.agrees(pair) {
                let _: u64 = checked.fetch_add(1, Ordering::Relaxed);
                let _: u64 = agreeing.fetch_add(1, Ordering::Relaxed);
                return None;
            }
            match compare(oracle, pair, &checked) {
                Ok(None) => {
                    let _: u64 = agreeing.fetch_add(1, Ordering::Relaxed);
                    None
                }
                Ok(Some(failure)) | Err(failure) => Some(failure),
            }
        })?;
        let arms = visit.arms().to_vec();
        let mut failure = visit.into_failure();
        let mut classes = Vec::with_capacity(arms.len());
        for index in 0..arms.len() {
            if failure.is_none() {
                let (compared, found) = compare_classes(&obligations, oracle, index)?;
                classes.push(compared);
                failure = found;
            }
        }
        Ok(Self {
            arms,
            checked: checked.into_inner(),
            agreeing: agreeing.into_inner(),
            failure,
            reads,
            classes,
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

    /// The reads of the core's arms against those of the specification's.
    #[must_use]
    pub fn reads(&self) -> &StepReads {
        &self.reads
    }

    /// For each arm, in `Step`'s order, the pairs compared on every value of the fields it reads
    /// when the obligations abstract its calls; 0 for any other arm.
    #[must_use]
    pub fn classes(&self) -> &[u64] {
        &self.classes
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
    let expected: NodeOut = decode(oracle, &spec).map_err(named)?;
    let given = step(node, event);
    let _: u64 = checked.fetch_add(1, Ordering::Relaxed);
    // As Rust values, so that nothing α leaves out, such as the places a sequence does not use,
    // differs either.
    if given == expected {
        return Ok(None);
    }
    let generated = given.alpha(oracle).map_err(failed)?;
    let hidden = if oracle.equal(&generated, &spec) {
        format!("\nα hides the difference: {given:?}\n  is not {expected:?}")
    } else {
        String::new()
    };
    Ok(Some(format!(
        "step and Step disagree\n{}\nnode: {node:?}\n  as {}\nevent: {event:?}\n  as \
         {}\ngenerated: {generated}\ntla-rs: {spec}{hidden}",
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
    if oracle.equal(&back, value) {
        return Ok(decoded);
    }
    Err(format!(
        "decode is not the inverse of α\nvalue: {value}\ndecoded: {decoded:?}\nα of it: {back}"
    ))
}

/// The arm `pair` belongs to, and its kind.
fn describe(pair: &AdmittedPair<'_>) -> String {
    let kind = match pair.kind() {
        PairKind::Exact => "exact",
        PairKind::Refilled => "refilled",
        PairKind::Represented => "represented",
        PairKind::Sampled => "sampled",
    };
    format!("arm: {} ({kind})", pair.arm())
}
