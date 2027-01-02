// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The arguments of the command `gate`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{take_flag, take_option};
use crate::utils::paths::join;
use crate::{Caps, ClusterGate, Command, CoreGate, RocqGate, UsageError};

#[derive(Clone, Copy, PartialEq, Eq)]
enum GateMode {
    Rocq,
    Core,
    Covering,
    States,
    Cluster,
}

/// Shared options parsed across all `gate` modes.
struct GateOpts {
    is_test: bool,
    root: PathBuf,
    library: Option<PathBuf>,
    build: Option<PathBuf>,
    rocq: Option<OsString>,
    rustc: Option<OsString>,
    cargo: Option<OsString>,
    explorer: Option<OsString>,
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
    let mode = take_mode(&mut args)?;
    let opts = parse_opts(root, library, &mut args, cwd)?;
    match mode {
        GateMode::Rocq => parse_rocq(opts, cwd),
        GateMode::Core => parse_core(opts, cwd),
        GateMode::Covering => parse_covering(opts, cwd),
        GateMode::States => parse_states(opts, cwd),
        GateMode::Cluster => parse_cluster(opts, cwd),
    }
}

fn take_mode(args: &mut Vec<&str>) -> Result<GateMode, UsageError> {
    let is_core = take_flag(args, "--core");
    let is_covering = take_flag(args, "--covering");
    let is_states = take_flag(args, "--states");
    let is_cluster = take_flag(args, "--cluster");
    let count = usize::from(is_core)
        + usize::from(is_covering)
        + usize::from(is_states)
        + usize::from(is_cluster);
    if count > 1 {
        return Err(UsageError::new(
            "only one of --core, --covering, --states, --cluster may be given",
        ));
    }
    Ok(if is_core {
        GateMode::Core
    } else if is_covering {
        GateMode::Covering
    } else if is_states {
        GateMode::States
    } else if is_cluster {
        GateMode::Cluster
    } else {
        GateMode::Rocq
    })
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
    let cargo = take_option(args, "--cargo")?.map(|p| program_arg(p, cwd));
    let explorer = take_option(args, "--explorer")?.map(|p| program_arg(p, cwd));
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
        cargo,
        explorer,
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
        return Err(UsageError::new(
            "--files goes with --core, --covering, --states, or --cluster",
        ));
    }
    if opts.rustc.is_some() {
        return Err(UsageError::new("--rustc goes with --core"));
    }
    if opts.cargo.is_some() {
        return Err(UsageError::new("--cargo goes with --states or --cluster"));
    }
    if opts.explorer.is_some() {
        return Err(UsageError::new("--explorer goes with --states"));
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
    forbid_common_non_core(&opts, "gate --core")?;
    if opts.cargo.is_some() {
        return Err(UsageError::new("gate --core does not take --cargo"));
    }
    if opts.explorer.is_some() {
        return Err(UsageError::new("gate --core does not take --explorer"));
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

fn parse_covering(opts: GateOpts, cwd: &Path) -> Result<Command, UsageError> {
    forbid_cluster_shared(&opts, "gate --covering")?;
    if opts.cargo.is_some() {
        return Err(UsageError::new("gate --covering does not take --cargo"));
    }
    if opts.explorer.is_some() {
        return Err(UsageError::new("gate --covering does not take --explorer"));
    }
    let (is_test, files, args) = (opts.is_test, opts.files.clone(), opts.args.clone());
    let gate = build_cluster_gate(opts);
    if is_test {
        if !args.is_empty() || files.is_some() {
            return Err(UsageError::new(
                "gate --covering --self-test takes no folder and no --files",
            ));
        }
        return Ok(Command::GateCoveringSelfTest { gate });
    }
    let (gate, folder) = require_files_and_folder(gate, files, &args, cwd, "gate --covering")?;
    Ok(Command::GateCovering { gate, folder })
}

fn parse_states(opts: GateOpts, cwd: &Path) -> Result<Command, UsageError> {
    forbid_cluster_shared(&opts, "gate --states")?;
    if opts.explorer.is_some() && opts.cargo.is_some() {
        return Err(UsageError::new(
            "gate --states does not take both --explorer and --cargo",
        ));
    }
    let (is_test, files, args, has_explorer) = (
        opts.is_test,
        opts.files.clone(),
        opts.args.clone(),
        opts.explorer.is_some(),
    );
    let gate = build_cluster_gate(opts);
    if is_test {
        if !args.is_empty() || files.is_some() || has_explorer {
            return Err(UsageError::new(
                "gate --states --self-test takes no folder, no --files and no --explorer",
            ));
        }
        return Ok(Command::GateStatesSelfTest { gate });
    }
    let (gate, folder) = require_files_and_folder(gate, files, &args, cwd, "gate --states")?;
    Ok(Command::GateStates { gate, folder })
}

fn parse_cluster(opts: GateOpts, cwd: &Path) -> Result<Command, UsageError> {
    forbid_cluster_shared(&opts, "gate --cluster")?;
    if opts.explorer.is_some() {
        return Err(UsageError::new("gate --cluster does not take --explorer"));
    }
    let (is_test, files, args) = (opts.is_test, opts.files.clone(), opts.args.clone());
    let gate = build_cluster_gate(opts);
    if is_test {
        if !args.is_empty() || files.is_some() {
            return Err(UsageError::new(
                "gate --cluster --self-test takes no folder and no --files",
            ));
        }
        return Ok(Command::GateClusterSelfTest { gate });
    }
    let (gate, folder) = require_files_and_folder(gate, files, &args, cwd, "gate --cluster")?;
    Ok(Command::GateCluster { gate, folder })
}

fn forbid_common_non_core(opts: &GateOpts, mode: &str) -> Result<(), UsageError> {
    if !opts.only.is_empty() {
        return Err(UsageError::new(format!("{mode} does not take --only")));
    }
    if opts.cases.is_some() {
        return Err(UsageError::new(format!("{mode} does not take --cases")));
    }
    Ok(())
}

fn forbid_cluster_shared(opts: &GateOpts, mode: &str) -> Result<(), UsageError> {
    forbid_common_non_core(opts, mode)?;
    if opts.rustc.is_some() {
        return Err(UsageError::new(format!("{mode} does not take --rustc")));
    }
    Ok(())
}

fn build_cluster_gate(opts: GateOpts) -> ClusterGate {
    let mut gate = ClusterGate::new(&opts.root);
    if let Some(library) = opts.library {
        gate = gate.with_library(library);
    }
    if let Some(build) = opts.build {
        gate = gate.with_build(build);
    }
    if let Some(rocq) = opts.rocq {
        gate = gate.with_rocq(rocq);
    }
    if let Some(cargo) = opts.cargo {
        gate = gate.with_cargo(cargo);
    }
    if let Some(explorer) = opts.explorer {
        gate = gate.with_explorer(explorer);
    }
    let jobs = opts.jobs.unwrap_or_else(|| gate.jobs());
    gate.with_jobs(jobs, opts.caps)
}

fn require_files_and_folder(
    gate: ClusterGate,
    files: Option<PathBuf>,
    args: &[String],
    cwd: &Path,
    mode: &str,
) -> Result<(ClusterGate, PathBuf), UsageError> {
    let Some(files) = files else {
        return Err(UsageError::new(format!("{mode} requires --files DIR")));
    };
    if args.len() != 1 {
        return Err(UsageError::new(format!("{mode} takes one folder")));
    }
    Ok((gate.with_files(files), canonical_join(cwd, &args[0])))
}

/// A program name without `/` is looked up in `PATH`.
fn program_arg(raw: &str, cwd: &Path) -> OsString {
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
