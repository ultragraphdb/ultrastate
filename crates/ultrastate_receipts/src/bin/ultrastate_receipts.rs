// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `ultrastate_receipts`: compares receipts and proof records with the files they name, and
//! writes records.
//!
//! ```text
//! ultrastate_receipts check [--root DIR] [--library DIR]
//! ultrastate_receipts stale [--root DIR] [--library DIR] [--targets stale|all|proofs|rocq]
//! ultrastate_receipts adopt FOLDER [--root DIR]
//! ultrastate_receipts status FILE [--root DIR] [--library DIR]
//! ultrastate_receipts write proof EXAMPLE [--module NAME]... [--print] [--root DIR]
//! ultrastate_receipts write named FILE SOURCE... [--root DIR]
//! ultrastate_receipts names rocq EXAMPLE [--root DIR] [--library DIR]
//! ultrastate_receipts gate [FOLDER]... [--only NAME...] [--root DIR] [--library DIR]
//! ultrastate_receipts gate --self-test [--root DIR] [--library DIR]
//! ```
//!
//! `gate` exits 0 when every specification is proved, 1 when one is not and 2 when it could not
//! run.
//! `check` exits 1 when the comparison fails; every other command exits 0 when it did its work.
//! An error exits 1 and a command line it does not take exits 2.

use std::process::ExitCode;

use ultrastate_receipts::Command;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cwd = std::env::current_dir().unwrap_or_default();
    let command = match Command::parse(&args, &cwd) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("ultrastate_receipts: {error}");
            return ExitCode::from(2);
        }
    };
    let (mut input, mut out, mut errors) = (std::io::stdin(), std::io::stdout(), std::io::stderr());
    match command.run(&mut input, &mut out, &mut errors) {
        Ok(status) => ExitCode::from(status),
        Err(error) => {
            eprintln!("ultrastate_receipts: {error}");
            ExitCode::FAILURE
        }
    }
}
