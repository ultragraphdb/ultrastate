// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The arguments of the command `gate`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{take_flag, take_option};
use crate::utils::paths::join;
use crate::{Caps, Command, CoreGate, RocqGate, UsageError};

/// Shared options parsed for both `gate` and `gate --core`.
struct GateOpts {
    is_test: bool,
    root: PathBuf,
    library: Option<PathBuf>,
    build: Option<PathBuf>,
    rocq: Option<std::ffi::OsString>,
    rustc: Option<std::ffi::OsString>,
    cases: Option<PathBuf>,
    files: Option<PathBuf>,
    caps: Caps,
    jobs: Option<usize>,
    only: Vec<String>,
    args: Vec<String>,
}

/// The command `gate` with the arguments `args`, on the checkout at `root` with the shared Rocq
/// library in the folder `library`, where one is given. Paths are taken from `cwd`.
pub(super) fn parse(
    root: &Path,
    library: Option<PathBuf>,
    args: &[&str],
    cwd: &Path,
) -> Result<Command, UsageError> {
    let mut args = args.to_vec();
    let is_core = take_flag(&mut args, "--core");
    let opts = parse_opts(root, library, &mut args, cwd)?;
    if is_core {
        parse_core(opts, cwd)
    } else {
        parse_rocq(opts, cwd)
    }
}

fn parse_opts(
    root: &Path,
    library: Option<PathBuf>,
    args: &mut Vec<&str>,
    cwd: &Path,
) -> Result<GateOpts, UsageError> {
    let is_test = take_flag(args, "--self-test");
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let build = take_option(args, "--build")?.map(|p| join(cwd, p));
    let rocq = take_option(args, "--rocq")?.map(|p| program_arg(p, cwd));
    let rustc = take_option(args, "--rustc")?.map(|p| program_arg(p, cwd));
    let cases = take_option(args, "--cases")?.map(|p| join(cwd, p));
    let files = take_option(args, "--files")?.map(|p| join(cwd, p));
    let defaults = Caps::default();
    let memory = take_number(args, "--memory-mb")?.unwrap_or(defaults.memory_mb());
    let time = take_number(args, "--seconds")?.map_or(defaults.time(), Duration::from_secs);
    let jobs = take_number(args, "--jobs")?.map(|n| usize::try_from(n).unwrap_or(usize::MAX));
    let mut only = Vec::new();
    if let Some(at) = args.iter().position(|arg| *arg == "--only") {
        let mut tail = args.split_off(at);
        let _option = tail.remove(0);
        if tail.is_empty() {
            return Err(UsageError::new("--only needs a name"));
        }
        only = tail.into_iter().map(str::to_owned).collect();
    }
    if let Some(unknown) = args
        .iter()
        .copied()
        .chain(only.iter().map(String::as_str))
        .find(|arg| arg.starts_with('-'))
    {
        return Err(UsageError::new(format!("unknown argument `{unknown}`")));
    }
    Ok(GateOpts {
        is_test,
        root,
        library,
        build,
        rocq,
        rustc,
        cases,
        files,
        caps: Caps::new(memory, time),
        jobs,
        only,
        args: args.iter().copied().map(str::to_owned).collect(),
    })
}

fn parse_rocq(opts: GateOpts, cwd: &Path) -> Result<Command, UsageError> {
    if opts.files.is_some() {
        return Err(UsageError::new("--files goes with --core"));
    }
    if opts.rustc.is_some() {
        return Err(UsageError::new("--rustc goes with --core"));
    }
    let mut gate = RocqGate::new(&opts.root);
    if let Some(library) = opts.library {
        gate = gate.with_library(library);
    }
    if let Some(build) = opts.build {
        gate = gate.with_build(build);
    }
    if let Some(rocq) = opts.rocq {
        gate = gate.with_rocq(rocq);
    }
    let has_cases = opts.cases.is_some();
    if let Some(cases) = opts.cases {
        gate = gate.with_cases(cases);
    }
    let jobs = opts.jobs.unwrap_or_else(|| gate.jobs());
    gate = gate.with_jobs(jobs, opts.caps);
    if opts.is_test {
        if !opts.args.is_empty() || !opts.only.is_empty() || has_cases {
            return Err(UsageError::new(
                "gate --self-test takes no folder, no --only and no --cases",
            ));
        }
        return Ok(Command::GateSelfTest { gate });
    }
    if has_cases && opts.args.len() != 1 {
        return Err(UsageError::new("--cases goes with one folder"));
    }
    let folders = opts.args.iter().map(|folder| canonical_join(cwd, folder));
    Ok(Command::Gate {
        folders: folders.collect(),
        gate: gate.with_only(opts.only),
    })
}

fn parse_core(opts: GateOpts, cwd: &Path) -> Result<Command, UsageError> {
    if !opts.only.is_empty() {
        return Err(UsageError::new("gate --core does not take --only"));
    }
    if opts.cases.is_some() {
        return Err(UsageError::new("gate --core does not take --cases"));
    }
    let mut gate = CoreGate::new(&opts.root);
    if let Some(library) = opts.library {
        gate = gate.with_library(library);
    }
    if let Some(build) = opts.build {
        gate = gate.with_build(build);
    }
    if let Some(rocq) = opts.rocq {
        gate = gate.with_rocq(rocq);
    }
    if let Some(rustc) = opts.rustc {
        gate = gate.with_rustc(rustc);
    }
    let jobs = opts.jobs.unwrap_or_else(|| gate.jobs());
    gate = gate.with_jobs(jobs, opts.caps);
    if opts.is_test {
        if !opts.args.is_empty() || opts.files.is_some() {
            return Err(UsageError::new(
                "gate --core --self-test takes no folder and no --files",
            ));
        }
        return Ok(Command::GateCoreSelfTest { gate });
    }
    let Some(files) = opts.files else {
        return Err(UsageError::new("gate --core requires --files DIR"));
    };
    if opts.args.len() != 1 {
        return Err(UsageError::new("gate --core takes one folder"));
    }
    let folder = canonical_join(cwd, &opts.args[0]);
    Ok(Command::GateCore {
        gate: gate.with_files(files),
        folder,
    })
}

/// A program name without `/` is looked up in `PATH`.
fn program_arg(raw: &str, cwd: &Path) -> std::ffi::OsString {
    if raw.contains('/') {
        join(cwd, raw).into_os_string()
    } else {
        raw.into()
    }
}

fn canonical_join(cwd: &Path, raw: &str) -> PathBuf {
    let folder = join(cwd, raw);
    folder.canonicalize().unwrap_or(folder)
}

/// Removes the first `name` with its value from `args` and returns the value, a number above 0.
fn take_number(args: &mut Vec<&str>, name: &str) -> Result<Option<u64>, UsageError> {
    let Some(value) = take_option(args, name)? else {
        return Ok(None);
    };
    match value.parse() {
        Ok(number) if number > 0 => Ok(Some(number)),
        _ => Err(UsageError::new(format!(
            "{name} needs a number above 0, not `{value}`"
        ))),
    }
}
