// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 06:26:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 5f58f20cbbf8, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 fffda7112cc3b313c458a156820fda1dbc3825143fdbb9a79a4df5a3963f0485

//! `paxos_single_check`: explores the generated cluster of `paxos_single` and, by mode, holds it to its
//! specification through `tla-rs`; the mode `obligation_steps` holds `step` to `Step` on the pairs
//! the obligations admit, and `alpha` checks α, both without exploring.
//!
//! ```text
//! paxos_single_check plain|steps|edges|obligation_steps|alpha [--threads=<n>] [--max_states=<n>]
//!     [--config=<model config>] [--receipt=<file>]
//! ```
//!
//! It prints the report's lines and, with `--receipt`, writes them to the file. It exits with 0
//! when the run passes, 1 when it fails, and 2 when it cannot run.

use std::process::ExitCode;

use paxos_single_check::{run, write_receipt, CheckArgs};

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let report = CheckArgs::parse(&words).and_then(|args| Ok((run(&args)?, args)));
    match report {
        Ok((report, args)) => {
            println!("{report}");
            if let Some(path) = args.receipt() {
                if let Err(error) = write_receipt(&report, path) {
                    eprintln!(
                        "paxos_single_check: the receipt {}: {error}",
                        path.display()
                    );
                    return ExitCode::from(2);
                }
            }
            if report.passes() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!("paxos_single_check: {error}");
            ExitCode::from(2)
        }
    }
}
