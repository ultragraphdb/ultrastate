// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:52:18 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 c7a19c625ca114dfe9bec67f09920b2de16949e37f8bca2357158a2fbdd65098

//! The type `CheckArgs`.

use std::path::{Path, PathBuf};

use ultrastate_tla::SpecPaths;

use crate::{CheckError, CheckMode, ParliamentClusterModel};

/// A run of the checks, as its command line gives it: the mode, the threads, the bound on the
/// states visited, and the model configuration; for a receipt, the file it goes to, the
/// control's check binary, the list of the errors the checks refuse, and whether the receipt is
/// compared rather than written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckArgs {
    mode: CheckMode,
    threads: usize,
    max_states: Option<usize>,
    config: PathBuf,
    receipt: Option<PathBuf>,
    control: Option<PathBuf>,
    refused: Option<PathBuf>,
    verify: bool,
}

impl CheckArgs {
    /// How the checks are called.
    pub const USAGE: &'static str =
        "usage: paxos_multi_check <plain|steps|edges|obligation_steps|alpha> \
[--threads=<n>] [--max_states=<n>] [--config=<model config>]\n       paxos_multi_check receipt \
--refused=<list> [--threads=<n>] [--config=<model config>] [--receipt=<file>] \
[--control=<check binary>] [--verify]";

    /// The run `args` describe: the mode, then the flags in any order. Without `--threads` the
    /// run takes every core; without `--config`, the configuration the crate was generated
    /// from, in the folder of the models the nearest `config.path` above the crate names. A
    /// receipt goes to `<core>.receipt.md` beside the crate's folder without `--receipt`.
    ///
    /// # Errors
    /// [`CheckError::Usage`] for a missing or unknown mode, an unknown argument, a count that
    /// is not a positive number, a flag without its file, `--max_states` with `receipt`, `receipt`
    /// without `--refused`, `--refused`, `--receipt`, `--control` or `--verify` with another mode, or no `--config` and no `config.path` above the crate;
    /// [`CheckError::Load`] when that file cannot be used.
    pub fn parse(args: &[String]) -> Result<Self, CheckError> {
        let mut words = args.iter();
        let name = words.next().ok_or_else(|| usage("no mode given"))?;
        let mode =
            CheckMode::named(name).ok_or_else(|| usage(&format!("an unknown mode {name}")))?;
        let mut parsed = Self {
            mode,
            threads: std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get),
            max_states: None,
            config: PathBuf::new(),
            receipt: None,
            control: None,
            refused: None,
            verify: false,
        };
        for word in words {
            parsed.flag(word)?;
        }
        let receipt = mode == CheckMode::Receipt;
        if receipt && parsed.max_states.is_some() {
            return Err(usage(
                "a receipt explores every reachable state: no --max_states",
            ));
        }
        if receipt && parsed.refused.is_none() {
            return Err(usage(
                "a receipt names the errors its checks refuse: --refused=<the list \
                 conformance/refused/checks.txt of ultrastate>",
            ));
        }
        let files = [&parsed.receipt, &parsed.control, &parsed.refused];
        if !receipt && (parsed.verify || files.iter().any(|file| file.is_some())) {
            return Err(usage(
                "--refused, --receipt, --control and --verify go with the mode receipt",
            ));
        }
        if receipt && parsed.receipt.is_none() {
            let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../paxos_multi.receipt.md");
            parsed.receipt = Some(file);
        }
        if parsed.config.as_os_str().is_empty() {
            parsed.config = default_config()?;
        }
        Ok(parsed)
    }

    /// Reads the flag `word` into the run.
    fn flag(&mut self, word: &str) -> Result<(), CheckError> {
        if let Some(digits) = word.strip_prefix("--threads=") {
            self.threads = count(word, digits)?;
        } else if let Some(digits) = word.strip_prefix("--max_states=") {
            self.max_states = Some(count(word, digits)?);
        } else if let Some(path) = word.strip_prefix("--config=") {
            self.config = file(word, path)?;
        } else if let Some(path) = word.strip_prefix("--receipt=") {
            self.receipt = Some(file(word, path)?);
        } else if let Some(path) = word.strip_prefix("--control=") {
            self.control = Some(file(word, path)?);
        } else if let Some(path) = word.strip_prefix("--refused=") {
            self.refused = Some(file(word, path)?);
        } else if word == "--verify" {
            self.verify = true;
        } else {
            return Err(usage(&format!("an unknown argument {word}")));
        }
        Ok(())
    }

    /// The run of `mode` with these threads and this model, on every reachable state, without
    /// a receipt: one of the checks a receipt runs.
    #[must_use]
    pub fn with_mode(&self, mode: CheckMode) -> Self {
        Self {
            mode,
            max_states: None,
            receipt: None,
            control: None,
            refused: None,
            verify: false,
            ..self.clone()
        }
    }

    /// What the run checks.
    #[must_use]
    pub fn mode(&self) -> CheckMode {
        self.mode
    }

    /// The threads the exploration or the check of the obligations' pairs runs on.
    #[must_use]
    pub fn threads(&self) -> usize {
        self.threads
    }

    /// The most states the exploration visits, if bounded.
    #[must_use]
    pub fn max_states(&self) -> Option<usize> {
        self.max_states
    }

    /// The model configuration the oracle loads.
    #[must_use]
    pub fn config(&self) -> &Path {
        &self.config
    }

    /// The file of the receipt; `None` for another mode.
    #[must_use]
    pub fn receipt(&self) -> Option<&Path> {
        self.receipt.as_deref()
    }

    /// The check binary of the receipt's control, if any.
    #[must_use]
    pub fn control(&self) -> Option<&Path> {
        self.control.as_deref()
    }

    /// The list of the errors the checks of a receipt refuse; `None` for another mode.
    #[must_use]
    pub fn refused(&self) -> Option<&Path> {
        self.refused.as_deref()
    }

    /// Whether the receipt is compared with the file rather than written to it.
    #[must_use]
    pub fn verify(&self) -> bool {
        self.verify
    }
}

/// The configuration the crate was generated from, in the folder of the models the nearest
/// `config.path` above the crate names.
fn default_config() -> Result<PathBuf, CheckError> {
    let paths = SpecPaths::find(Path::new(env!("CARGO_MANIFEST_DIR")))?;
    paths
        .map(|paths| paths.config().join(ParliamentClusterModel::CONFIG))
        .ok_or_else(|| usage("no config.path above the crate: name the model with --config"))
}

/// The usage error `message`.
fn usage(message: &str) -> CheckError {
    CheckError::Usage(message.to_owned())
}

/// The file `path` of the argument `word`.
fn file(word: &str, path: &str) -> Result<PathBuf, CheckError> {
    if path.is_empty() {
        return Err(usage(&format!("{word}: a file")));
    }
    Ok(PathBuf::from(path))
}

/// The positive count `digits` of the argument `word`.
fn count(word: &str, digits: &str) -> Result<usize, CheckError> {
    digits
        .parse()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| usage(&format!("{word}: a positive number")))
}
