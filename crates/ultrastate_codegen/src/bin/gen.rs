// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `gen`: a `TLA-core` node specification's model to a `no_std` Rust crate.
//!
//! ```text
//! gen [--multiple_out_files] [--folder_out_name=<name>] <spec folder> <model config> <out>
//! ```
//!
//! With an existing folder as `<out>`, it writes the crate `<out>/<name>`; otherwise one file.

use std::process::ExitCode;

use ultrastate_codegen::GenCommand;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match GenCommand::parse(&args).and_then(|command| command.run()) {
        Ok(report) => {
            eprintln!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("gen: {error}");
            ExitCode::FAILURE
        }
    }
}
