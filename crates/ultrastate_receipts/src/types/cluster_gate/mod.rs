// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Gate-owned verification of `UltraCluster` covering lemmas, exploration state comparisons,
//! and cluster receipts (`rocq/cluster.receipt.md`), with zero dependency on `ultrastate_rust`.

mod agree_parse;
mod cluster;
mod covering;
mod fixture;
mod printed_cluster;
mod probe;
mod runner;
mod self_test;
mod states;
mod states_meta;

pub use self_test::{ClusterCase, ClusterCaseKind, CLUSTER_CASES};

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::types::rocq_gate::Outcome;
use crate::utils::paths::join;
use crate::{Caps, PropertyStatus, ReceiptError, CLUSTER};

const REFUSED: &str = include_str!("../../../../../conformance/refused/cluster.txt");

/// Result of running [`ClusterGate`] verification for covering, states, or cluster mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterProved {
    outcomes: BTreeMap<String, Outcome>,
    states_kept: u64,
    state_files: u64,
    successors: u64,
    sweep: String,
    conditions: Option<String>,
    properties: Vec<(String, PropertyStatus)>,
    skipped: bool,
}

impl ClusterProved {
    pub(super) fn skipped() -> Self {
        Self {
            outcomes: BTreeMap::new(),
            states_kept: 0,
            state_files: 0,
            successors: 0,
            sweep: String::new(),
            conditions: None,
            properties: Vec::new(),
            skipped: true,
        }
    }

    pub(super) fn with_outcomes(outcomes: BTreeMap<String, Outcome>) -> Self {
        Self {
            outcomes,
            states_kept: 0,
            state_files: 0,
            successors: 0,
            sweep: String::new(),
            conditions: None,
            properties: Vec::new(),
            skipped: false,
        }
    }

    pub(super) fn single(claim: impl Into<String>, outcome: Outcome) -> Self {
        let mut outcomes = BTreeMap::new();
        let _prev = outcomes.insert(claim.into(), outcome);
        Self::with_outcomes(outcomes)
    }

    /// Outcomes for every claim checked during this run.
    #[must_use]
    pub const fn outcomes(&self) -> &BTreeMap<String, Outcome> {
        &self.outcomes
    }

    /// Number of kept states verified.
    #[must_use]
    pub const fn states_kept(&self) -> u64 {
        self.states_kept
    }

    /// Number of `States_<k>.v` files verified.
    #[must_use]
    pub const fn state_files(&self) -> u64 {
        self.state_files
    }

    /// Total successors summed across verified state files.
    #[must_use]
    pub const fn successors(&self) -> u64 {
        self.successors
    }

    /// First line of `sweep.txt` without elapsed wall-time (`", sec=..."`).
    #[must_use]
    pub fn sweep(&self) -> &str {
        &self.sweep
    }

    /// Conditions lemma (`Some("Next_covers")` for covering search).
    #[must_use]
    pub fn conditions(&self) -> Option<&str> {
        self.conditions.as_deref()
    }

    /// Per-property statuses in `rocq/proof.txt` order.
    #[must_use]
    pub fn properties(&self) -> &[(String, PropertyStatus)] {
        &self.properties
    }

    /// Whether verification was skipped because `rocq/cluster.receipt.md` was already current.
    #[must_use]
    pub const fn is_skipped(&self) -> bool {
        self.skipped
    }

    /// Whether every claim holds (or verification was skipped as current).
    #[must_use]
    pub fn is_proved(&self) -> bool {
        self.skipped || (!self.outcomes.is_empty() && self.outcomes.values().all(Outcome::holds))
    }
}

/// Gate that verifies covering lemmas, kept exploration states, and `rocq/cluster.receipt.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterGate {
    root: PathBuf,
    library: Option<PathBuf>,
    build: PathBuf,
    files: Option<PathBuf>,
    rocq: OsString,
    cargo: OsString,
    explorer: Option<OsString>,
    jobs: usize,
    caps: Caps,
    expected_refused: Option<String>,
    only_claim: Option<String>,
}

impl ClusterGate {
    /// Creates a cluster gate on checkout `root` with `target/rocq`, `rocq` and `cargo` from
    /// `PATH`, half the cores, and [`Caps::default`].
    #[must_use]
    pub fn new(root: &Path) -> Self {
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        Self {
            root: root.to_path_buf(),
            library: None,
            build: join(root, "target/rocq"),
            files: None,
            rocq: "rocq".into(),
            cargo: "cargo".into(),
            explorer: None,
            jobs: (cores / 2).max(1),
            caps: Caps::default(),
            expected_refused: Some(REFUSED.to_owned()),
            only_claim: None,
        }
    }

    /// Sets the shared `UltraState` library folder (deriving sibling `step/` and `cluster/`).
    #[must_use]
    pub fn with_library(mut self, library: impl Into<PathBuf>) -> Self {
        self.library = Some(library.into());
        self
    }

    /// Sets the out-of-tree build directory.
    #[must_use]
    pub fn with_build(mut self, build: impl Into<PathBuf>) -> Self {
        self.build = build.into();
        self
    }

    /// Sets the `--files DIR` containing pre-generated `covering/` and/or `states/Text.v`.
    #[must_use]
    pub fn with_files(mut self, files: impl Into<PathBuf>) -> Self {
        self.files = Some(files.into());
        self
    }

    /// Sets the `rocq` binary path or program name.
    #[must_use]
    pub fn with_rocq(mut self, rocq: impl Into<OsString>) -> Self {
        self.rocq = rocq.into();
        self
    }

    /// Sets the `cargo` binary path or program name.
    #[must_use]
    pub fn with_cargo(mut self, cargo: impl Into<OsString>) -> Self {
        self.cargo = cargo.into();
        self
    }

    /// Sets an external explorer program for `gate --states` (forbidden on `gate --cluster`).
    #[must_use]
    pub fn with_explorer(mut self, explorer: impl Into<OsString>) -> Self {
        self.explorer = Some(explorer.into());
        self
    }

    /// Sets parallelism and per-job resource caps.
    #[must_use]
    pub const fn with_jobs(mut self, jobs: usize, caps: Caps) -> Self {
        self.jobs = jobs;
        self.caps = caps;
        self
    }

    /// How many jobs run at a time.
    #[must_use]
    pub const fn jobs(&self) -> usize {
        self.jobs
    }

    /// Pins the expected contents of `conformance/refused/cluster.txt`.
    #[must_use]
    pub fn with_expected_refused(mut self, text: impl Into<String>) -> Self {
        self.expected_refused = Some(text.into());
        self
    }

    /// Restricts verification to a single claim name (used by self-tests).
    #[must_use]
    pub(crate) fn with_only_claim(mut self, claim: impl Into<String>) -> Self {
        self.only_claim = Some(claim.into());
        self
    }

    /// Verifies covering lemmas for `folder` without writing a receipt.
    pub fn run_covering(&self, folder: &Path, out: &mut impl Write) -> Result<u8, ReceiptError> {
        let proved = self.verify_covering(folder, out)?;
        Ok(u8::from(!proved.is_proved()))
    }

    /// Runs covering-search verification on `folder` and returns per-claim outcomes.
    pub fn verify_covering(
        &self,
        folder: &Path,
        out: &mut impl Write,
    ) -> Result<ClusterProved, ReceiptError> {
        covering::run_covering(self, folder, out)
    }

    /// Verifies exploration states for `folder` without writing a receipt.
    pub fn run_states(&self, folder: &Path, out: &mut impl Write) -> Result<u8, ReceiptError> {
        let proved = self.verify_states(folder, out)?;
        Ok(u8::from(!proved.is_proved()))
    }

    /// Runs state-comparison verification on `folder` and returns outcomes and metadata.
    pub fn verify_states(
        &self,
        folder: &Path,
        out: &mut impl Write,
    ) -> Result<ClusterProved, ReceiptError> {
        states::run_states(self, folder, out)
    }

    /// Verifies the full cluster pipeline for `folder` and seals `rocq/cluster.receipt.md`.
    pub fn run_cluster(&self, folder: &Path, out: &mut impl Write) -> Result<u8, ReceiptError> {
        let proved = self.verify_cluster(folder, out)?;
        Ok(u8::from(!proved.is_proved()))
    }

    /// Runs the full cluster verification pipeline on `folder` and seals `rocq/cluster.receipt.md`.
    pub fn verify_cluster(
        &self,
        folder: &Path,
        out: &mut impl Write,
    ) -> Result<ClusterProved, ReceiptError> {
        cluster::run_cluster(self, folder, out)
    }

    /// Runs the covering-mode self-test suite.
    pub fn self_test_covering(&self, out: &mut impl Write) -> Result<u8, ReceiptError> {
        self_test::run_covering_self_test(self, out)
    }

    /// Runs the states-mode self-test suite.
    pub fn self_test_states(&self, out: &mut impl Write) -> Result<u8, ReceiptError> {
        self_test::run_states_self_test(self, out)
    }

    /// Runs the cluster-mode self-test suite.
    pub fn self_test_cluster(&self, out: &mut impl Write) -> Result<u8, ReceiptError> {
        self_test::run_cluster_self_test(self, out)
    }

    pub(super) fn check_list(&self) -> Result<(), ReceiptError> {
        let file = self.root.join(CLUSTER);
        let bytes = std::fs::read(&file).map_err(|error| ReceiptError::io(&file, &error))?;
        if let Some(expected) = &self.expected_refused {
            if bytes != expected.as_bytes() {
                return Err(ReceiptError::invalid(format!(
                    "{} differs from the list this gate was built with",
                    file.display()
                )));
            }
        }
        Ok(())
    }
}

pub(super) fn emit(out: &mut impl Write, text: &str) -> Result<(), ReceiptError> {
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|error| ReceiptError::io(Path::new("standard output"), &error))
}

pub(super) fn emit_outcomes(
    out: &mut impl Write,
    label: &str,
    outcomes: &BTreeMap<String, Outcome>,
) -> Result<(), ReceiptError> {
    for (claim, outcome) in outcomes {
        emit(out, &format!("{label}: {claim}: {outcome}\n"))?;
    }
    Ok(())
}
