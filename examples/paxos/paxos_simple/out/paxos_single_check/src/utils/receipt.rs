// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 07:59:12 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 98f72e72df93, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 583f846c0c7337c5bbd66a6a2f02c9c8617805c45bdd460c97b03be8d5e8879f

//! Writing a receipt, and comparing one with the file it went to.

use crate::ConformanceReceipt;

/// The heading of the section `--verify` does not compare.
pub(crate) const RUN_SECTION: &str = "## Run";

/// Writes `receipt` to its file.
///
/// # Errors
/// The error of writing the file.
pub fn write_receipt(receipt: &ConformanceReceipt) -> std::io::Result<()> {
    std::fs::write(receipt.file(), format!("{receipt}\n"))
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
