// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The arguments of the command `gate`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{take_flag, take_option};
use crate::utils::paths::join;
use crate::{Caps, Command, RocqGate, UsageError};

/// The command `gate` with the arguments `args`, on the checkout at `root` with the shared Rocq
/// library in the folder `library`, where one is given. Paths are taken from `cwd`.
pub(super) fn parse(
    root: &Path,
    library: Option<PathBuf>,
    args: &[&str],
    cwd: &Path,
) -> Result<Command, UsageError> {
    let mut args = args.to_vec();
    let is_test = take_flag(&mut args, "--self-test");
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut gate = RocqGate::new(&root);
    if let Some(library) = library {
        gate = gate.with_library(library);
    }
    if let Some(build) = take_option(&mut args, "--build")? {
        gate = gate.with_build(join(cwd, build));
    }
    if let Some(rocq) = take_option(&mut args, "--rocq")? {
        // A name without a folder is looked up in the PATH.
        let program = if rocq.contains('/') {
            join(cwd, rocq).into_os_string()
        } else {
            rocq.into()
        };
        gate = gate.with_rocq(program);
    }
    let cases = take_option(&mut args, "--cases")?;
    if let Some(cases) = cases {
        gate = gate.with_cases(join(cwd, cases));
    }
    let caps = Caps::default();
    let memory = take_number(&mut args, "--memory-mb")?.unwrap_or(caps.memory_mb());
    let time = take_number(&mut args, "--seconds")?.map_or(caps.time(), Duration::from_secs);
    let jobs = take_number(&mut args, "--jobs")?;
    let jobs = jobs.map_or(gate.jobs(), |jobs| {
        usize::try_from(jobs).unwrap_or(usize::MAX)
    });
    gate = gate.with_jobs(jobs, Caps::new(memory, time));
    let mut only = Vec::new();
    if let Some(at) = args.iter().position(|arg| *arg == "--only") {
        only = args.split_off(at);
        let _option = only.remove(0);
        if only.is_empty() {
            return Err(UsageError::new("--only needs a name"));
        }
    }
    let mut rest = args.iter().chain(&only);
    if let Some(unknown) = rest.find(|arg| arg.starts_with('-')) {
        return Err(UsageError::new(format!("unknown argument `{unknown}`")));
    }
    if is_test {
        if !args.is_empty() || !only.is_empty() || cases.is_some() {
            let why = "gate --self-test takes no folder, no --only and no --cases";
            return Err(UsageError::new(why));
        }
        return Ok(Command::GateSelfTest { gate });
    }
    if cases.is_some() && args.len() != 1 {
        return Err(UsageError::new("--cases goes with one folder"));
    }
    let folders = args.iter().map(|folder| {
        let folder = join(cwd, folder);
        folder.canonicalize().unwrap_or(folder)
    });
    Ok(Command::Gate {
        folders: folders.collect(),
        gate: gate.with_only(only.into_iter().map(str::to_owned).collect()),
    })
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
