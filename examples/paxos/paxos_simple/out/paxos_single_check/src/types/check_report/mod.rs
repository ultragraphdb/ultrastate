// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 6f05a21bc0f71eebc4aec07420a999601c5b781bf93f38f670fedf3a2b4145c5

//! The type `CheckReport`.

mod check_report_display;

use ultrastate_sweep::{Checker, Receipt, SweepError};

use crate::{CheckArgs, CheckMode, EdgeCounts, SynodClusterModel};

/// What a run found: its settings, the exploration's counts and how it ended, the invariants it
/// found violated, the counts of the check it ran, and its failures. A run passes when it has
/// neither a violated invariant nor a failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckReport {
    mode: CheckMode,
    threads: usize,
    max_states: Option<usize>,
    receipt: Receipt,
    ended: String,
    violated: Vec<&'static str>,
    pairs: Option<(usize, usize)>,
    edges: Option<EdgeCounts>,
    failures: Vec<String>,
}

impl CheckReport {
    /// The report of the joined run `checker` of `args`. A run that ended neither complete nor
    /// at its bound fails.
    #[must_use]
    pub fn new(args: &CheckArgs, checker: &Checker<SynodClusterModel>) -> Self {
        let mut failures = Vec::new();
        let ended = match checker.outcome() {
            Ok(_) => "complete".to_owned(),
            Err(SweepError::Bounded { bound, .. }) => format!("at {bound}"),
            Err(error) => {
                failures.push(format!("the exploration failed: {error}"));
                "failed".to_owned()
            }
        };
        Self {
            mode: args.mode(),
            threads: args.threads(),
            max_states: args.max_states(),
            receipt: checker.receipt(),
            ended,
            violated: checker.discoveries().into_keys().collect(),
            pairs: None,
            edges: None,
            failures,
        }
    }

    /// The report with the distinct pairs of node and event the exploration applied and those
    /// step agreement checked. It fails unless the two are equal.
    #[must_use]
    pub fn with_pairs(mut self, applied: usize, checked: usize) -> Self {
        if checked != applied {
            self.failures.push(format!(
                "{checked} distinct pairs checked of the {applied} the exploration applied"
            ));
        }
        self.pairs = Some((applied, checked));
        self
    }

    /// The report with the counts of a successor-set run.
    #[must_use]
    pub fn with_edges(mut self, counts: EdgeCounts) -> Self {
        self.edges = Some(counts);
        self
    }

    /// The report with `failure`, if any: the first disagreement a check found.
    #[must_use]
    pub fn with_failure(mut self, failure: Option<String>) -> Self {
        self.failures.extend(failure);
        self
    }

    /// Whether the run found no violated invariant and no failure.
    #[must_use]
    pub fn passes(&self) -> bool {
        self.violated.is_empty() && self.failures.is_empty()
    }

    /// What the run checked.
    #[must_use]
    pub fn mode(&self) -> CheckMode {
        self.mode
    }

    /// The exploration's counts.
    #[must_use]
    pub fn receipt(&self) -> &Receipt {
        &self.receipt
    }

    /// How the exploration ended: `complete`, or at the bound it names.
    #[must_use]
    pub fn ended(&self) -> &str {
        &self.ended
    }

    /// The invariants the exploration found violated, by name.
    #[must_use]
    pub fn violated(&self) -> &[&'static str] {
        &self.violated
    }

    /// The distinct pairs of node and event the exploration applied and those checked, after
    /// step agreement.
    #[must_use]
    pub fn pairs(&self) -> Option<(usize, usize)> {
        self.pairs
    }

    /// The counts of a successor-set run.
    #[must_use]
    pub fn edges(&self) -> Option<EdgeCounts> {
        self.edges
    }

    /// The failures: the first disagreement, a count of pairs that falls short, an exploration
    /// that failed.
    #[must_use]
    pub fn failures(&self) -> &[String] {
        &self.failures
    }
}
