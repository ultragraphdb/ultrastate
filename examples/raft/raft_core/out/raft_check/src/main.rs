// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 cc97e1d074035b8c96eae487c4bc7d60e4869fd4344c575ff341aa7bbfd3fb6e

//! `raft_check`: explores the generated cluster of `raft` and, by mode, holds it to its
//! specification through `tla-rs`; the mode `obligation_steps` holds `step` to `Step` on the pairs
//! the obligations admit, and `alpha` checks α, both without exploring. The mode `receipt` runs
//! every check and writes the receipt of `raft`, or with `--verify` compares it with the file.
//!
//! ```text
//! raft_check plain|steps|edges|obligation_steps|alpha [--threads=<n>] [--max_states=<n>]
//!     [--config=<model config>]
//! raft_check receipt --refused=<list> [--threads=<n>] [--config=<model config>]
//!     [--receipt=<file>] [--control=<check binary>] [--verify]
//! ```
//!
//! It prints each report's lines. It exits with 0 when the run passes, 1 when it fails, and 2
//! when it cannot run. A receipt is written only when every check passes; `--verify` fails when
//! the receipt differs from the file above its section "Run", or the file was edited. `--refused`
//! names ultrastate's list of the errors the checks refuse, `conformance/refused/checks.txt`: a
//! crate generated with another list writes and verifies no receipt.

use std::process::ExitCode;

use raft_check::{
    run, verify_receipt, write_receipt, CheckArgs, CheckError, CheckMode, ConformanceReceipt,
};

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let outcome = CheckArgs::parse(&words).and_then(|args| match args.mode() {
        CheckMode::Receipt => receipt(&args),
        CheckMode::Plain
        | CheckMode::Steps
        | CheckMode::Edges
        | CheckMode::ObligationSteps
        | CheckMode::Alpha => check(&args),
    });
    outcome.unwrap_or_else(|error| {
        eprintln!("raft_check: {error}");
        ExitCode::from(2)
    })
}

/// Runs the one check `args` describe and prints its report.
fn check(args: &CheckArgs) -> Result<ExitCode, CheckError> {
    let report = run(args)?;
    println!("{report}");
    Ok(if report.passes() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Runs every check of the receipt `args` describe, then writes the receipt, or compares it with
/// its file, when every check passes.
fn receipt(args: &CheckArgs) -> Result<ExitCode, CheckError> {
    let receipt = ConformanceReceipt::run(args, |report| println!("{report}"))?;
    let file = receipt.file().display().to_string();
    let failures = receipt.failures();
    if !failures.is_empty() {
        for failure in failures {
            eprintln!("failure: {}", failure.replace('\n', "\n  "));
        }
        eprintln!("raft_check: no receipt written: a check failed");
        return Ok(ExitCode::FAILURE);
    }
    if args.verify() {
        return Ok(match verify_receipt(&receipt) {
            Ok(differences) if differences.is_empty() => {
                println!("receipt: {file} agrees");
                ExitCode::SUCCESS
            }
            Ok(differences) => {
                eprintln!("{}", differences.join("\n"));
                eprintln!("raft_check: the receipt {file} differs from this run");
                ExitCode::FAILURE
            }
            Err(error) => {
                eprintln!("raft_check: the receipt {file}: {error}");
                ExitCode::from(2)
            }
        });
    }
    if let Err(error) = write_receipt(&receipt) {
        eprintln!("raft_check: the receipt {file}: {error}");
        return Ok(ExitCode::from(2));
    }
    println!("receipt: written to {file}");
    Ok(ExitCode::SUCCESS)
}
