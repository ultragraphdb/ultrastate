// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:30 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 02d432d4f3dd1861e6ec370d5c575a35c1c2d3b2474732ae5bfa9f7a6298a440

//! The sources of a receipt as Markdown: a line for each thing the claims depend on, and the lines
//! that inform.

use std::fmt;

use ultrastate_tla::TlaModel;

use super::ReceiptSources;
use crate::utils::sources::REFUSED_SHA256;

impl ReceiptSources {
    /// The section "Sources": what the claims depend on.
    pub(crate) fn section(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "## Sources\n")?;
        writeln!(
            f,
            "The claims depend on the specification, the core and the errors the checks refuse, each \
             by its SHA-256, and on `tla-rs`, by its commit. `make check-receipts` of ultrastate \
             compares them with the files in the checkout:\n"
        )?;
        let (config, digest) = &self.config;
        named(f, "Configuration", config, digest)?;
        for (module, of_module) in &self.modules {
            named(f, "Module", module, of_module)?;
        }
        let (files, core) = &self.core;
        named(f, "Core", "paxos_single", core)?;
        named(f, "Version", "tla-rs", TlaModel::TLA_RS_REV)?;
        named(
            f,
            "Refused errors",
            "conformance/refused/checks.txt",
            REFUSED_SHA256,
        )?;
        writeln!(
            f,
            "\nA file of the specification counts whole, comments included. The core counts by the \
             code of its {files} files below their headers: its SHA-256 is that of one line \
             `<sha256>  <path>` for each, in the order of the paths.\n"
        )
    }

    /// The lines of the section "Run": the check crate, and the headers' values.
    pub(crate) fn information(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (files, check) = &self.check;
        writeln!(
            f,
            "- Check crate: `paxos_single_check`, {files} files, SHA-256 `{check}`"
        )?;
        for (key, values) in &self.headers {
            for (value, carrying) in values {
                writeln!(f, "- {key}: `{value}`: {carrying} files")?;
            }
        }
        Ok(())
    }
}

/// The line that names the thing `name` of the kind `kind` by `value`.
fn named(f: &mut fmt::Formatter<'_>, kind: &str, name: &str, value: &str) -> fmt::Result {
    writeln!(f, "- {kind} `{name}`: `{value}`")
}
