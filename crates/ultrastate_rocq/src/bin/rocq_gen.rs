// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `rocq_gen <rocq folder> <out folder>`: writes the Rocq text of the specification beside the
//! folder.

use std::path::Path;
use std::process::ExitCode;

use ultrastate_rocq::{CaseLimits, Cases, RocqError, Translation};

fn run(rocq: &Path, out: &Path) -> Result<(), RocqError> {
    for file in Translation::read(rocq)?.files()? {
        let path = out.join(file.path());
        let folder = path.parent().unwrap_or(out);
        std::fs::create_dir_all(folder)
            .and_then(|()| std::fs::write(&path, file.text()))
            .map_err(|error| RocqError::new(&format!("{}: {error}", path.display()), None))?;
    }
    Ok(())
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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.as_slice() {
        [flag, dir, rocq] if flag == "--cases" => cases(Path::new(dir), Path::new(rocq)),
        [rocq, out] => run(Path::new(rocq), Path::new(out)),
        _ => {
            eprintln!(
                "usage: rocq_gen <rocq folder> <out folder> | rocq_gen --cases <dir> <rocq folder>"
            );
            return ExitCode::from(2);
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rocq_gen: {error}");
            ExitCode::FAILURE
        }
    }
}
