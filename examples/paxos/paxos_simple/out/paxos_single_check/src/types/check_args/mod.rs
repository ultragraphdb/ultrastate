// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 06:26:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 5f58f20cbbf8, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 d1a158b1dfc17ceddbb12b3fc499abe06694c4142836d92162549a192d0d42ef

//! The type `CheckArgs`.

use std::path::{Path, PathBuf};

use crate::{CheckError, CheckMode, SynodClusterModel};

/// A run of the checks, as its command line gives it: the mode, the threads, the bound on the
/// states visited, the model configuration, and the file the receipt goes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckArgs {
    mode: CheckMode,
    threads: usize,
    max_states: Option<usize>,
    config: PathBuf,
    receipt: Option<PathBuf>,
}

impl CheckArgs {
    /// How the checks are called.
    pub const USAGE: &'static str =
        "usage: paxos_single_check <plain|steps|edges|obligation_steps|alpha> [--threads=<n>] \
[--max_states=<n>] [--config=<model config>] [--receipt=<file>]";

    /// The run `args` describe: the mode, then the flags in any order. Without `--threads` the
    /// run takes every core; without `--config`, the configuration the crate was generated
    /// from.
    ///
    /// # Errors
    /// [`CheckError::Usage`] for a missing or unknown mode, an unknown argument, or a count
    /// that is not a positive number.
    pub fn parse(args: &[String]) -> Result<Self, CheckError> {
        let mut words = args.iter();
        let name = words.next().ok_or_else(|| usage("no mode given"))?;
        let mode =
            CheckMode::named(name).ok_or_else(|| usage(&format!("an unknown mode {name}")))?;
        let mut parsed = Self {
            mode,
            threads: std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get),
            max_states: None,
            config: Path::new(env!("CARGO_MANIFEST_DIR")).join(SynodClusterModel::CONFIG),
            receipt: None,
        };
        for word in words {
            if let Some(digits) = word.strip_prefix("--threads=") {
                parsed.threads = count(word, digits)?;
            } else if let Some(digits) = word.strip_prefix("--max_states=") {
                parsed.max_states = Some(count(word, digits)?);
            } else if let Some(path) = word.strip_prefix("--config=") {
                parsed.config = PathBuf::from(path);
            } else if let Some(path) = word.strip_prefix("--receipt=") {
                parsed.receipt = Some(PathBuf::from(path));
            } else {
                return Err(usage(&format!("an unknown argument {word}")));
            }
        }
        Ok(parsed)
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

    /// The file the receipt is written to, if any.
    #[must_use]
    pub fn receipt(&self) -> Option<&Path> {
        self.receipt.as_deref()
    }
}

/// The usage error `message`.
fn usage(message: &str) -> CheckError {
    CheckError::Usage(message.to_owned())
}

/// The positive count `digits` of the argument `word`.
fn count(word: &str, digits: &str) -> Result<usize, CheckError> {
    digits
        .parse()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| usage(&format!("{word}: a positive number")))
}
