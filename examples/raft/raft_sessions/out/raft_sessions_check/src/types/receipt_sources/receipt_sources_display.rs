// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 663c00469a717e3020b625309554e296dd4b1290647c2c80b23bad190ffdcbfa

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
        named(f, "Core", "raft_sessions", core)?;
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
            "- Check crate: `raft_sessions_check`, {files} files, SHA-256 `{check}`"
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
