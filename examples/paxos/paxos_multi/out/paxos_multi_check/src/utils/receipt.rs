// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 67c78ce5da669a4cbf6b4b5b5a967c709ca16b77b912e654f6ee07181ea7fa62

//! Writing a receipt, and comparing one with the file it went to.

use crate::ConformanceReceipt;

/// The heading of the section `--verify` does not compare.
pub(crate) const RUN_SECTION: &str = "## Run";

/// Writes `receipt` to its file: to a file beside it first, then renamed over it, so the file
/// is either the old receipt or the whole new one.
///
/// # Errors
/// The error of writing or renaming the file.
pub fn write_receipt(receipt: &ConformanceReceipt) -> std::io::Result<()> {
    let file = receipt.file();
    let mut partial = file.as_os_str().to_owned();
    partial.push(".partial");
    std::fs::write(&partial, format!("{receipt}\n"))?;
    std::fs::rename(&partial, file)
}

/// The lines in which `receipt` and its file differ above the section "Run", each as the file
/// has it (`-`) and as the receipt has it (`+`); empty when they agree.
///
/// # Errors
/// The error of reading the file.
pub fn verify_receipt(receipt: &ConformanceReceipt) -> std::io::Result<Vec<String>> {
    let written = std::fs::read_to_string(receipt.file())?;
    let fresh = receipt.to_string();
    let (old, new) = (compared(&written), compared(&fresh));
    let mut differences = Vec::new();
    for i in 0..old.len().max(new.len()) {
        let (a, b) = (old.get(i), new.get(i));
        if a != b {
            differences.push(format!("line {}:", i + 1));
            differences.extend(a.map(|line| format!("- {line}")));
            differences.extend(b.map(|line| format!("+ {line}")));
        }
    }
    Ok(differences)
}

/// The lines of `text` above the section "Run".
fn compared(text: &str) -> Vec<&str> {
    text.lines()
        .take_while(|line| *line != RUN_SECTION)
        .collect()
}
