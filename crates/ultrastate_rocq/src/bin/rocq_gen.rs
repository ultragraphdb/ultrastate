// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `rocq_gen <rocq folder> <out folder>`: writes the Rocq text of the specification beside the
//! folder.

use std::path::Path;
use std::process::ExitCode;

use ultrastate_rocq::{RocqError, Translation};

fn run(rocq: &Path, out: &Path) -> Result<(), RocqError> {
    let translation = Translation::read(rocq)?;
    let write = |name: &str, text: String| {
        std::fs::write(out.join(name), text)
            .map_err(|error| RocqError::new(&error.to_string(), None))
    };
    write("Spec.v", translation.spec()?)?;
    write("Exec.v", translation.exec()?)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [rocq, out] = args.as_slice() else {
        eprintln!("usage: rocq_gen <rocq folder> <out folder>");
        return ExitCode::from(2);
    };
    match run(Path::new(rocq), Path::new(out)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rocq_gen: {error}");
            ExitCode::FAILURE
        }
    }
}
