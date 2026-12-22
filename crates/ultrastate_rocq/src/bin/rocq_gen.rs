// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `rocq_gen <rocq folder> [<out folder>]` tries the invariant on the small models and writes the
//! Rocq text of the specification beside the folder, by default into its `out/`. `--check`
//! compares `out/` with what would be written, and `--cases` writes the comparison with TLA+.

use std::path::Path;
use std::process::ExitCode;

use ultrastate_rocq::{CaseLimits, Cases, GeneratedFolder, RocqError, Translation};

const USAGE: &str = "usage: rocq_gen <rocq folder> [<out folder>] | \
    rocq_gen --check <rocq folder> | rocq_gen --cases <dir> <rocq folder>";

/// Writes the files of the proof in the folder `rocq` to `out`, once the invariant has passed
/// its trial on the small models.
fn write(rocq: &Path, out: &Path) -> Result<(), RocqError> {
    let out = GeneratedFolder::new(out)?;
    let translation = Translation::read(rocq)?;
    let files = translation.files()?;
    Cases::try_invariant(rocq, &translation, &CaseLimits::default())?;
    out.write(&files)
}

/// Refuses an `out/` in the folder `rocq` that differs from what is generated now.
fn check(rocq: &Path) -> Result<(), RocqError> {
    let out = GeneratedFolder::new(&rocq.join("out"))?;
    let found = out.differences(&Translation::read(rocq)?.files()?)?;
    if found.is_empty() {
        return Ok(());
    }
    let what = format!("files that differ:\n{}", found.join("\n"));
    Err(RocqError::new(&what, None))
}

/// Writes the cases of the translation of `rocq` into `dir`, and prints their numbers.
fn cases(dir: &Path, rocq: &Path) -> Result<(), RocqError> {
    let translation = Translation::read(rocq)?;
    let cases = Cases::compute(rocq, &translation, &CaseLimits::default())?;
    cases.write(dir)?;
    for counts in cases.counts() {
        println!("{counts}");
    }
    for note in cases.notes() {
        println!("note: {note}");
    }
    Ok(())
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.as_slice() {
        [flag, dir, rocq] if flag == "--cases" => cases(Path::new(dir), Path::new(rocq)),
        [flag, rocq] if flag == "--check" => check(Path::new(rocq)),
        [flag, ..] if flag.starts_with('-') => return usage(),
        [rocq] => write(Path::new(rocq), &Path::new(rocq).join("out")),
        [rocq, out] => write(Path::new(rocq), Path::new(out)),
        _ => return usage(),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rocq_gen: {error}");
            ExitCode::FAILURE
        }
    }
}
