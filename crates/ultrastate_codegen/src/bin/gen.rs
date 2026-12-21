// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `gen`: a `TLA-core` node specification's model to a `no_std` Rust crate.
//!
//! ```text
//! gen [--multiple_out_files] [--skip_obligations] [--obligation_budget=<n>] [--check_crate]
//!     [--unsigned] [--sizes=<config>] [--in_place] [--manifest=standalone]
//!     --folder_out_name=<name> <spec folder> <model config> <out folder>
//! ```
//!
//! It checks the model's obligations, then writes the crate `<out folder>/<name>`: one
//! `src/lib.rs`, or with `--multiple_out_files` one file per item group. With
//! `--skip_obligations` it writes the crate unchecked, and the header says so.
//! `--obligation_budget` sets the obligations' budget of evaluations a check, 200000000 by
//! default, which the header records. With `--check_crate` it also writes the check crate
//! `<out folder>/<name>_check`. With `--unsigned` the crate stores integers unsigned, up to `u64`,
//! and computes in `i64`; a domain with a negative value is refused.
//!
//! With `--sizes=<config>` the model is checked as `<model config>` sets it, and the crate printed for
//! the integer constants `<config>` gives, up to `i64`: the sizes of the program. A set written `a..b`
//! takes the sizes; a definition that depends on a resized constant in another way is refused. A
//! check crate explores the model, so with `--check_crate` the sizes are those of `<model config>`,
//! which may name itself: `--sizes=<model config>`. With `--in_place` the crate also holds
//! `step_in_place`, which changes the node where it lies and gives the output alone; the check crate
//! compares it with `step` on every pair of node and event it checks `step` on. With
//! `--manifest=standalone` the crates' manifests inherit nothing from UltraState's workspace: they
//! take the edition, the minimum Rust version, the version, the license and whether the core is
//! published from `crate.toml` beside the specification's `config.path`.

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
