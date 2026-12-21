// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod gen_command_options;
mod gen_command_run;

use std::path::{Path, PathBuf};

use self::gen_command_options::Options;
use crate::{GenError, IntStorage};

/// How `gen` is called.
pub(crate) const USAGE: &str = "usage: gen [--multiple_out_files] [--skip_obligations] \
[--obligation_budget=<n>] [--check_crate] [--unsigned] [--sizes=<config>] \
[--in_place] [--manifest=standalone] --folder_out_name=<name> <spec folder> <model config> <out folder>";

/// A run of `gen`, as its command line gives it: the flags, the folder that holds the module
/// defining `Step`, the model's configuration, and the existing folder that receives the crate
/// `<out>/<name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenCommand {
    flags: Vec<String>,
    options: Options,
    crate_name: String,
    spec_dir: PathBuf,
    config: PathBuf,
    out: PathBuf,
}

impl GenCommand {
    /// The run `args` describe: flags (`--multiple_out_files`, `--skip_obligations`,
    /// `--obligation_budget=<n>`, `--check_crate`, `--unsigned`, `--sizes=<config>`, `--in_place`,
    /// `--manifest=standalone`, `--folder_out_name=<name>`) in any position,
    /// then the spec folder, the model config and the out path.
    ///
    /// # Errors
    /// [`GenError::Usage`] for an unknown flag, another manifest, a budget other than a positive integer, a
    /// missing `--folder_out_name`, a crate name outside `[a-z][a-z0-9_]*`, or other than three
    /// paths.
    pub fn parse(args: &[String]) -> Result<Self, GenError> {
        let (flags, paths): (Vec<String>, Vec<String>) =
            args.iter().cloned().partition(|a| a.starts_with("--"));
        let options = Options::read(&flags)?;
        let [spec_dir, config, out] = paths.as_slice() else {
            return Err(GenError::Usage(format!(
                "{} paths given, 3 expected\n{USAGE}",
                paths.len()
            )));
        };
        let Some(crate_name) = options.crate_name.clone() else {
            return Err(GenError::Usage(format!(
                "--folder_out_name=<name>: the folder and name of the crate\n{USAGE}"
            )));
        };
        Ok(Self {
            flags,
            options,
            crate_name,
            spec_dir: PathBuf::from(spec_dir),
            config: PathBuf::from(config),
            out: PathBuf::from(out),
        })
    }

    /// Whether the crate is laid out one module per type and arm.
    #[must_use]
    pub fn is_multiple(&self) -> bool {
        self.options.multiple
    }

    /// Whether the crate is written without checking the obligations first.
    #[must_use]
    pub fn skips_obligations(&self) -> bool {
        self.options.skip_obligations
    }

    /// The obligations' budget of evaluations a check: `--obligation_budget`, or the
    /// obligations' default.
    #[must_use]
    pub fn obligation_budget(&self) -> u64 {
        self.options.budget
    }

    /// Whether the run writes the check crate `<out>/<name>_check` beside the crate.
    #[must_use]
    pub fn writes_check_crate(&self) -> bool {
        self.options.check_crate
    }

    /// How the crate holds integers: with `--unsigned`, stored unsigned and computed in `i64`.
    #[must_use]
    pub fn storage(&self) -> IntStorage {
        if self.options.unsigned {
            IntStorage::Unsigned
        } else {
            IntStorage::Signed
        }
    }

    /// Whether the crate also steps in place.
    #[must_use]
    pub fn steps_in_place(&self) -> bool {
        self.options.in_place
    }

    /// Whether the crates' manifests inherit nothing: `--manifest=standalone`.
    #[must_use]
    pub fn stands_alone(&self) -> bool {
        self.options.standalone
    }

    /// The file that gives the sizes the crate is printed for, if not the model's: `--sizes`.
    #[must_use]
    pub fn sizes(&self) -> Option<&Path> {
        self.options.sizes.as_deref()
    }

    /// The crate's name, and its folder's below the out folder.
    #[must_use]
    pub fn crate_name(&self) -> &str {
        &self.crate_name
    }

    /// The folder that holds the module defining `Step`.
    #[must_use]
    pub fn spec_dir(&self) -> &Path {
        &self.spec_dir
    }

    /// The model's configuration; its root module is the `.tla` file of the same stem.
    #[must_use]
    pub fn config(&self) -> &Path {
        &self.config
    }

    /// The folder that receives the crate.
    #[must_use]
    pub fn out(&self) -> &Path {
        &self.out
    }

    /// The run as a command from the repository's root `top`, which `make check-generated`
    /// replays: `gen`, the flags as given, and each path, that of `--sizes` included, from `top` where it lies below it.
    #[must_use]
    pub fn command_line(&self, top: &Path) -> String {
        let from_top = |p: &Path| {
            let abs = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
            abs.strip_prefix(top)
                .map_or_else(|_| p.display().to_string(), |r| r.display().to_string())
        };
        let mut words = vec!["gen".to_owned()];
        words.extend(self.flags.iter().map(|flag| match &self.options.sizes {
            Some(sizes) if flag.starts_with("--sizes=") => format!("--sizes={}", from_top(sizes)),
            Some(_) | None => flag.clone(),
        }));
        words.extend([
            from_top(&self.spec_dir),
            from_top(&self.config),
            from_top(&self.out),
        ]);
        words.join(" ")
    }
}
