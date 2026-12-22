// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Explores Raft's generated cluster by a covering search and prints what it found.
//!
//! `raft_cover [--compare] [--threads=<n>]`
//!
//! With `--compare` it also explores every state, on `n` threads, and fails unless the kept states
//! cover them all and are among them. The exit status is 0 when no claim is violated, 1 when one
//! is, and 2 when the search or the comparison fails.

use raft_cover::{Comparison, RaftCovering};
use std::process::ExitCode;
use ultrastate_sweep::{CoveringSearch, SweepError};

/// Runs the search, and the comparison if `threads` are given for it; the exit status.
fn explore(threads: Option<usize>) -> Result<u8, SweepError> {
    let report = CoveringSearch::new(RaftCovering::default()).run()?;
    println!("{report}");
    for (claim, path) in report.violations() {
        println!("{claim} is violated after {} steps:", path.len());
        for (_, action) in path.steps() {
            println!("  {action:?}");
        }
    }
    if let Some(threads) = threads {
        let comparison = Comparison::of(RaftCovering::default(), report.kept(), threads)?;
        println!("{comparison}");
        if !comparison.agrees() {
            return Ok(2);
        }
    }
    Ok(u8::from(!report.violations().is_empty()))
}

fn main() -> ExitCode {
    let (mut compare, mut threads) = (false, 1);
    for argument in std::env::args().skip(1) {
        let count = argument.strip_prefix("--threads=").map(str::parse);
        match (argument.as_str(), count) {
            ("--compare", _) => compare = true,
            (_, Some(Ok(count))) => threads = count,
            _ => {
                eprintln!("usage: raft_cover [--compare] [--threads=<n>]");
                return ExitCode::from(2);
            }
        }
    }
    match explore(compare.then_some(threads)) {
        Ok(status) => ExitCode::from(status),
        Err(error) => {
            eprintln!("raft_cover: {error}");
            ExitCode::from(2)
        }
    }
}
