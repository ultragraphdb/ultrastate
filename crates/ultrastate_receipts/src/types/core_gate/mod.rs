// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Gate-owned verification of a generated Rust core against `Spec.v`, sealing
//! `rocq/core.receipt.md`.

pub(crate) mod manifest;
mod plan;
pub(crate) mod printed_core;
mod probe;
mod reads;
mod runner;
mod self_test;

pub use self_test::{CoreCase, CORE_CASES};

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

use manifest::audit_manifest;
use plan::CorePlan;
use reads::verify_core_reads;
use runner::{
    build_and_run_check, build_libraries, compile_and_print_spec, compile_and_probe_core,
    make_runner, run_assumptions_probe, CoreWorkspace,
};

use crate::types::rocq_gate::{BuildFolder, Outcome, RocqTool};
use crate::utils::paths::{join, shown};
use crate::utils::pins::rocq_pin;
use crate::utils::text_files::read_text;
use crate::{Caps, CoreReceipt, ReceiptError, RocqProof, RocqSource, Status, RUST};

/// The list of planted core errors compiled into this gate.
const REFUSED: &str = include_str!("../../../../../conformance/refused/rust.txt");

/// Result of running [`CoreGate::verify`] on one core folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreProved {
    outcomes: BTreeMap<String, Outcome>,
    cases: u64,
    lemmas: u64,
    skipped: bool,
}

impl CoreProved {
    fn known() -> Self {
        Self {
            outcomes: BTreeMap::new(),
            cases: 0,
            lemmas: 0,
            skipped: true,
        }
    }

    fn single(claim: impl Into<String>, outcome: Outcome, lemmas: u64) -> Self {
        let mut outcomes = BTreeMap::new();
        let _prev = outcomes.insert(claim.into(), outcome);
        Self {
            outcomes,
            cases: 0,
            lemmas,
            skipped: false,
        }
    }

    /// Outcomes for every claim checked during this run.
    #[must_use]
    pub const fn outcomes(&self) -> &BTreeMap<String, Outcome> {
        &self.outcomes
    }

    /// Total Rocq-evaluated cases (`Lib` + `Init` + `Cases_<Arm>`).
    #[must_use]
    pub const fn cases(&self) -> u64 {
        self.cases
    }

    /// Total verified gate-probe lemma claims.
    #[must_use]
    pub const fn lemmas(&self) -> u64 {
        self.lemmas
    }

    /// Whether verification was skipped because `rocq/core.receipt.md` was already current.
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

/// Gate that verifies generated Rust cores independently of `rust_gen` and writes
/// `rocq/core.receipt.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreGate {
    root: PathBuf,
    library: Option<PathBuf>,
    build: PathBuf,
    files: Option<PathBuf>,
    rocq: OsString,
    rustc: OsString,
    jobs: usize,
    caps: Caps,
    expected_refused: Option<String>,
    only_claim: Option<String>,
}

impl CoreGate {
    /// Creates a core gate on checkout `root` with `target/rocq`, `rocq` and `rustc` from `PATH`,
    /// half the cores, and [`Caps::default`].
    #[must_use]
    pub fn new(root: &Path) -> Self {
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        Self {
            root: root.to_path_buf(),
            library: None,
            build: join(root, "target/rocq"),
            files: None,
            rocq: "rocq".into(),
            rustc: "rustc".into(),
            jobs: (cores / 2).max(1),
            caps: Caps::default(),
            expected_refused: Some(REFUSED.to_owned()),
            only_claim: None,
        }
    }

    /// Sets the shared `UltraState` library folder (and its sibling `step/` for `UltraStep`).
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

    /// Sets the `--files DIR` containing pre-generated `lemmas/*.v`.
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

    /// Sets the `rustc` binary path or program name.
    #[must_use]
    pub fn with_rustc(mut self, rustc: impl Into<OsString>) -> Self {
        self.rustc = rustc.into();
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

    /// Pins the expected contents of `conformance/refused/rust.txt`.
    #[must_use]
    pub fn with_expected_refused(mut self, text: impl Into<String>) -> Self {
        self.expected_refused = Some(text.into());
        self
    }

    /// Verifies `folder` and seals `rocq/core.receipt.md`, returning 0 on pass or 1 on failure.
    pub fn run(&self, folder: &Path, out: &mut impl Write) -> Result<u8, ReceiptError> {
        let proved = self.verify(folder, out)?;
        Ok(u8::from(!proved.is_proved()))
    }

    /// Runs the 11-step core verification pipeline on `folder`.
    pub fn verify(&self, folder: &Path, out: &mut impl Write) -> Result<CoreProved, ReceiptError> {
        self.check_list()?;
        let receipt = CoreReceipt::new(folder, &self.root, self.library.as_deref());
        let label = shown(folder, &self.root);
        let label = if label.is_empty() { "." } else { &label };
        if receipt.compare()?.status() == Status::Current {
            emit(out, &format!("{label}: current\n"))?;
            return Ok(CoreProved::known());
        }
        let sibling = receipt.rocq_proof().compare()?;
        if sibling.status() != Status::Current {
            return Err(ReceiptError::invalid(format!(
                "sibling `{}` is {}",
                RocqProof::RECORD,
                sibling.status()
            )));
        }
        let before = receipt.snapshot()?;
        let crate_name = before.config().crate_name();
        let manifest = match audit_manifest(
            before.crate_folder(),
            crate_name,
            &self.root,
            &receipt.library(),
        ) {
            Ok(audited) => audited,
            Err(problems) => {
                let outcome = Outcome::Refused(problems.join("; "));
                emit(out, &format!("{label}: manifest: {outcome}\n"))?;
                return Ok(CoreProved::single("manifest", outcome, 0));
            }
        };
        if self.only_claim.as_deref() == Some("manifest") {
            return Ok(CoreProved::single("manifest", Outcome::Proved, 0));
        }
        let proved = self.run_checks_and_probes(
            &receipt,
            &before,
            manifest.edition(),
            manifest.check_entry(),
            label,
            out,
        )?;
        if self.only_claim.is_some() || !proved.is_proved() {
            return Ok(proved);
        }
        let after = receipt.snapshot()?;
        if after != before {
            return Err(ReceiptError::invalid(
                "core inputs changed during verification; receipt not written",
            ));
        }
        let sibling_after = receipt.rocq_proof().compare()?;
        if sibling_after.status() != Status::Current {
            return Err(ReceiptError::invalid(format!(
                "sibling `{}` became {} during verification; receipt not written",
                RocqProof::RECORD,
                sibling_after.status()
            )));
        }
        receipt.write_snapshot(&before, proved.cases(), proved.lemmas())?;
        emit(
            out,
            &format!(
                "{label}: sealed ({} cases, {} lemmas)\n",
                proved.cases(),
                proved.lemmas()
            ),
        )?;
        Ok(proved)
    }

    fn run_checks_and_probes(
        &self,
        receipt: &CoreReceipt,
        before: &crate::CoreSnapshot,
        edition: &str,
        check_entry: &Path,
        label: &str,
        out: &mut impl Write,
    ) -> Result<CoreProved, ReceiptError> {
        let crate_name = before.config().crate_name();
        let instance = before.config().instance();
        let files_dir = self
            .files
            .as_deref()
            .ok_or_else(|| ReceiptError::invalid("gate --core requires --files DIR"))?;
        let tool = RocqTool::find(&self.rocq, &rocq_pin(&self.root)?)?;
        let _lock = BuildFolder::lock(&self.build)?;
        let ws = CoreWorkspace::new(&self.build, &format!("core/{label}"));
        ws.clear_core()?;
        let runner = make_runner(self.jobs, self.caps);
        let (lib, step) = (receipt.library(), receipt.step_library());
        build_libraries(&ws, &tool, &lib, &step, runner)?;
        let spec_rel = if receipt.rocq_proof().source()? == RocqSource::Rocq {
            "Spec.v"
        } else {
            "out/Spec.v"
        };
        let spec = compile_and_print_spec(
            &ws,
            &tool,
            &receipt.folder().join(spec_rel),
            instance,
            runner,
        )?;
        let axioms = read_text(&join(&self.root, RocqProof::AXIOMS))?;
        let assumptions = run_assumptions_probe(&ws, &tool, &spec, instance, &axioms, runner)?;
        if !assumptions.holds() {
            return failed_claim(out, label, "Assumptions", assumptions);
        }
        if self.only_claim.as_deref() == Some("Assumptions") {
            return Ok(CoreProved::single("Assumptions", assumptions, 1));
        }
        let hand_dir = receipt.folder().join(CoreReceipt::HAND_FOLDER);
        let plan = CorePlan::load(files_dir, &hand_dir, &spec).map_err(ReceiptError::invalid)?;
        if let Err(why) = verify_core_reads(before.crate_folder(), &spec, plan.arm_contracts()) {
            return failed_claim(out, label, "reads", Outcome::Refused(why));
        }
        if self.only_claim.as_deref() == Some("reads") {
            return Ok(CoreProved::single("reads", Outcome::Proved, 0));
        }
        let emitted = match build_and_run_check(
            &ws,
            &self.rustc,
            edition,
            before.crate_folder(),
            check_entry,
            crate_name,
            &spec,
            runner,
        )? {
            Ok(files) => files,
            Err(outcome) => return failed_claim(out, label, "check", outcome),
        };
        let only = self.only_claim.as_deref();
        let (mut outcomes, cases, probe_lemmas) = compile_and_probe_core(
            &ws, &tool, &spec, &plan, &emitted, instance, &axioms, only, runner,
        )?;
        let _a = outcomes.insert("Assumptions".to_owned(), assumptions);
        let proved = CoreProved {
            outcomes,
            cases,
            lemmas: probe_lemmas + 1,
            skipped: false,
        };
        emit_outcomes(out, label, &proved)?;
        Ok(proved)
    }

    fn check_list(&self) -> Result<(), ReceiptError> {
        let file = self.root.join(RUST);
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

fn failed_claim(
    out: &mut impl Write,
    label: &str,
    claim: &str,
    outcome: Outcome,
) -> Result<CoreProved, ReceiptError> {
    emit(out, &format!("{label}: {claim}: {outcome}\n"))?;
    Ok(CoreProved::single(claim, outcome, 0))
}

fn emit_outcomes(
    out: &mut impl Write,
    label: &str,
    proved: &CoreProved,
) -> Result<(), ReceiptError> {
    for (claim, outcome) in proved.outcomes() {
        emit(out, &format!("{label}: {claim}: {outcome}\n"))?;
    }
    Ok(())
}

fn emit(out: &mut impl Write, text: &str) -> Result<(), ReceiptError> {
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|error| ReceiptError::io(Path::new("standard output"), &error))
}
