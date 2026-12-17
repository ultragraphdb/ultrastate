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
// Content:    sha256 fc1c23ed7409b8d181b58d7cdbd14d7483727c33c0bf46842a025ad37020d1c2

//! The type `ConformanceReceipt`.

mod conformance_receipt_claims;
mod conformance_receipt_display;
mod conformance_receipt_gaps;
mod conformance_receipt_run;

use std::path::PathBuf;
use std::time::Duration;

use ultrastate_tla::{ModelCheck, ObligationReport};

use crate::{CheckReport, ControlRun};

/// The receipt of `paxos_multi`: every check that establishes one of its claims, run in full on
/// the model, and what the receipt names besides: the model's constants, the SHA-256 of the
/// configuration and of each module the model reads, and the values of the generated crates'
/// headers with the SHA-256 of their `Content:` lines. It passes when every
/// check passes and the counts agree across the checks; only then is it written, as Markdown, by
/// its `Display`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceReceipt {
    config: PathBuf,
    file: PathBuf,
    constants: Vec<String>,
    digests: Vec<(String, String)>,
    headers: Vec<(&'static str, Vec<(String, usize)>)>,
    content: (usize, String),
    model_check: ModelCheck,
    obligations: Result<ObligationReport, String>,
    /// The obligations' budget of evaluations a check.
    budget: u64,
    /// Whether the configuration replaces `NodeOut`, which `tla-rs` then checks in place of
    /// the specification's.
    replaced: bool,
    alpha: CheckReport,
    obligation_steps: CheckReport,
    steps: CheckReport,
    edges: CheckReport,
    control: Option<ControlRun>,
    initial_states: usize,
    properties: Vec<&'static str>,
    threads: usize,
    times: Vec<(&'static str, Duration)>,
}

impl ConformanceReceipt {
    /// Why the receipt cannot be written: each check's failures, by check, and each count that
    /// two checks report differently. Empty when it passes.
    #[must_use]
    pub fn failures(&self) -> Vec<String> {
        let mut failures = Vec::new();
        let check = &self.model_check;
        if !check.passes() {
            let what = check.violation().or(check.message()).unwrap_or("no detail");
            failures.push(format!("tla-rs: {}: {what}", check.status()));
        }
        if let Err(error) = &self.obligations {
            failures.push(format!("the obligations: {error}"));
        }
        for report in [
            &self.alpha,
            &self.obligation_steps,
            &self.steps,
            &self.edges,
        ] {
            let mode = report.mode().name();
            failures.extend(report.failures().iter().map(|f| format!("{mode}: {f}")));
            for name in report.violated() {
                failures.push(format!("{mode}: the exploration found {name} violated"));
            }
            if let Some(ended) = report.ended().filter(|e| *e != "complete") {
                failures.push(format!("{mode}: the exploration ended {ended}"));
            }
        }
        if check.passes() {
            failures.extend(self.relation_failures());
        }
        if let Some(control) = &self.control {
            failures.extend(control.failures());
        }
        failures
    }

    /// Why `tla-rs`'s search, which passed, is not the one the other checks rely on: it does not
    /// explore `Init` and `Next`, its distinct states are not as many as the exploration of the
    /// generated cluster reached, or, once the successor sets agree, the states compared are
    /// not as many, or its steps, the states it generated less the initial ones, are not the
    /// successors compared.
    fn relation_failures(&self) -> Vec<String> {
        let check = &self.model_check;
        let reached = self
            .steps
            .receipt()
            .map_or(0, ultrastate_sweep::Receipt::states);
        let mut failures = Vec::new();
        if !check.explores_init_and_next() {
            failures.push(format!(
                "tla-rs explored the initial predicate {} and the next-state relation {}, not \
                 `Init` and `Next`, which the other checks evaluate",
                check.init().join(" /\\ "),
                check.next().unwrap_or("none")
            ));
        }
        let distinct = check.distinct().and_then(|d| usize::try_from(d).ok());
        if distinct != Some(reached) {
            failures.push(format!(
                "tla-rs reached {} distinct states, the generated cluster {reached}",
                distinct.map_or_else(|| "no".to_owned(), |d| d.to_string())
            ));
        }
        let Some(edges) = self.edges.edges().filter(|_| self.edges.passes()) else {
            return failures;
        };
        if edges.states() != reached {
            failures.push(format!(
                "the exploration reached {reached} states, and the successors of {} were compared",
                edges.states()
            ));
        }
        let steps = (check.generated())
            .and_then(|g| usize::try_from(g).ok())
            .and_then(|g| g.checked_sub(self.initial_states));
        if steps != Some(edges.spec()) {
            failures.push(format!(
                "tla-rs took {} steps, and {} of its successors were compared",
                steps.map_or_else(|| "no".to_owned(), |s| s.to_string()),
                edges.spec()
            ));
        }
        failures
    }

    /// Whether every check passed and the counts agree.
    #[must_use]
    pub fn passes(&self) -> bool {
        self.failures().is_empty()
    }

    /// The file the receipt goes to.
    #[must_use]
    pub fn file(&self) -> &std::path::Path {
        &self.file
    }

    /// `tla-rs`'s model check of the cluster specification.
    #[must_use]
    pub fn model_check(&self) -> &ModelCheck {
        &self.model_check
    }

    /// The reports of α, step agreement on the obligations' pairs, step agreement on the
    /// exploration, and the successor sets, in that order.
    #[must_use]
    pub fn reports(&self) -> [&CheckReport; 4] {
        [
            &self.alpha,
            &self.obligation_steps,
            &self.steps,
            &self.edges,
        ]
    }

    /// The run of the control, if one was given.
    #[must_use]
    pub fn control(&self) -> Option<&ControlRun> {
        self.control.as_ref()
    }
}
