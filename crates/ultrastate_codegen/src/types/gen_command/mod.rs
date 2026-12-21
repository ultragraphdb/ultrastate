// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod gen_command_run;

use std::path::{Path, PathBuf};

use ultrastate_tla::ObligationSettings;

use crate::{GenError, IntStorage};

/// How `gen` is called.
pub(crate) const USAGE: &str = "usage: gen [--multiple_out_files] [--skip_obligations] \
[--obligation_budget=<n>] [--check_crate] [--unsigned] [--sizes=<config>] \
[--in_place] --folder_out_name=<name> <spec folder> <model config> <out folder>";

/// A run of `gen`, as its command line gives it: the flags, the folder that holds the module
/// defining `Step`, the model's configuration, and the existing folder that receives the crate
/// `<out>/<name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenCommand {
    flags: Vec<String>,
    multiple: bool,
    skip_obligations: bool,
    budget: u64,
    check_crate: bool,
    unsigned: bool,
    in_place: bool,
    sizes: Option<PathBuf>,
    crate_name: String,
    spec_dir: PathBuf,
    config: PathBuf,
    out: PathBuf,
}

impl GenCommand {
    /// The run `args` describe: flags (`--multiple_out_files`, `--skip_obligations`,
    /// `--obligation_budget=<n>`, `--check_crate`, `--unsigned`, `--sizes=<config>`, `--in_place`,
    /// `--folder_out_name=<name>`) in any position,
    /// then the spec folder, the model config and the out path.
    ///
    /// # Errors
    /// [`GenError::Usage`] for an unknown flag, a budget other than a positive integer, a
    /// missing `--folder_out_name`, a crate name outside `[a-z][a-z0-9_]*`, or other than three
    /// paths.
    pub fn parse(args: &[String]) -> Result<Self, GenError> {
        let (flags, paths): (Vec<String>, Vec<String>) =
            args.iter().cloned().partition(|a| a.starts_with("--"));
        let mut multiple = false;
        let mut skip_obligations = false;
        let mut budget = ObligationSettings::new().budget();
        let mut check_crate = false;
        let mut unsigned = false;
        let mut in_place = false;
        let mut sizes = None;
        let mut crate_name = None;
        for flag in &flags {
            if flag == "--multiple_out_files" {
                multiple = true;
            } else if flag == "--skip_obligations" {
                skip_obligations = true;
            } else if let Some(n) = flag.strip_prefix("--obligation_budget=") {
                budget = n.parse().ok().filter(|n| *n > 0).ok_or_else(|| {
                    GenError::Usage(format!("{flag}: a budget of evaluations above 0"))
                })?;
            } else if flag == "--check_crate" {
                check_crate = true;
            } else if flag == "--unsigned" {
                unsigned = true;
            } else if flag == "--in_place" {
                in_place = true;
            } else if let Some(path) = flag.strip_prefix("--sizes=") {
                sizes = Some(PathBuf::from(path));
            } else if let Some(name) = flag.strip_prefix("--folder_out_name=") {
                let valid = name.starts_with(|c: char| c.is_ascii_lowercase())
                    && name
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
                if !valid {
                    return Err(GenError::Usage(format!(
                        "{flag}: a crate name of lowercase letters, digits and `_`, starting with a letter"
                    )));
                }
                crate_name = Some(name.to_owned());
            } else {
                return Err(GenError::Usage(format!("unknown flag {flag}\n{USAGE}")));
            }
        }
        let [spec_dir, config, out] = paths.as_slice() else {
            return Err(GenError::Usage(format!(
                "{} paths given, 3 expected\n{USAGE}",
                paths.len()
            )));
        };
        let Some(crate_name) = crate_name else {
            return Err(GenError::Usage(format!(
                "--folder_out_name=<name>: the folder and name of the crate\n{USAGE}"
            )));
        };
        Ok(Self {
            flags,
            multiple,
            skip_obligations,
            budget,
            check_crate,
            unsigned,
            in_place,
            sizes,
            crate_name,
            spec_dir: PathBuf::from(spec_dir),
            config: PathBuf::from(config),
            out: PathBuf::from(out),
        })
    }

    /// Whether the crate is laid out one module per type and arm.
    #[must_use]
    pub fn is_multiple(&self) -> bool {
        self.multiple
    }

    /// Whether the crate is written without checking the obligations first.
    #[must_use]
    pub fn skips_obligations(&self) -> bool {
        self.skip_obligations
    }

    /// The obligations' budget of evaluations a check: `--obligation_budget`, or the
    /// obligations' default.
    #[must_use]
    pub fn obligation_budget(&self) -> u64 {
        self.budget
    }

    /// Whether the run writes the check crate `<out>/<name>_check` beside the crate.
    #[must_use]
    pub fn writes_check_crate(&self) -> bool {
        self.check_crate
    }

    /// How the crate holds integers: with `--unsigned`, stored unsigned and computed in `i64`.
    #[must_use]
    pub fn storage(&self) -> IntStorage {
        if self.unsigned {
            IntStorage::Unsigned
        } else {
            IntStorage::Signed
        }
    }

    /// Whether the crate also steps in place.
    #[must_use]
    pub fn steps_in_place(&self) -> bool {
        self.in_place
    }

    /// The file that gives the sizes the crate is printed for, if not the model's: `--sizes`.
    #[must_use]
    pub fn sizes(&self) -> Option<&Path> {
        self.sizes.as_deref()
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
        words.extend(self.flags.iter().map(|flag| match &self.sizes {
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
