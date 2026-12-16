// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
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
