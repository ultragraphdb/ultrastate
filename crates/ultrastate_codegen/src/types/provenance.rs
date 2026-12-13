// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use crate::utils::git::git;
use crate::utils::texts::{GENERATED_MARK, LICENSE, TLA_RS_COMMIT};
use crate::utils::utc::utc_now;

/// What made a generated file, from what, and when: the header every generated file opens with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    generated: String,
    source: String,
    commit: String,
    committed: bool,
    model: String,
    command: String,
}

impl Provenance {
    /// The provenance of a file generated now from the module file `source_file` in the folder
    /// `spec_dir`, under the model constants `model` (as `N = 3, ...`), by `command`. The
    /// source is a path from the repository's root, so the header names no machine.
    #[must_use]
    pub fn collect(spec_dir: &Path, source_file: &str, model: &str, command: &str) -> Self {
        let top = git(spec_dir, &["rev-parse", "--show-toplevel"]);
        let full = spec_dir.join(source_file);
        let source = full
            .strip_prefix(&top)
            .map_or_else(|_| full.display().to_string(), |p| p.display().to_string());
        let dirty = git(spec_dir, &["status", "--porcelain", "--", source_file]);
        Self::new(
            &utc_now(),
            &source,
            &git(spec_dir, &["rev-parse", "--short=12", "HEAD"]),
            dirty.is_empty(),
            model,
            command,
        )
    }

    /// The provenance with each part given: the time, the source path and its commit, whether
    /// the source is committed, the model constants and the command.
    #[must_use]
    pub fn new(
        generated: &str,
        source: &str,
        commit: &str,
        committed: bool,
        model: &str,
        command: &str,
    ) -> Self {
        Self {
            generated: generated.to_owned(),
            source: source.to_owned(),
            commit: commit.to_owned(),
            committed,
            model: model.to_owned(),
            command: command.to_owned(),
        }
    }

    /// The header as `//` comment lines, with the blank line after it.
    #[must_use]
    pub fn header(&self) -> String {
        let state = if self.committed {
            "committed"
        } else {
            "uncommitted changes"
        };
        format!(
            "// {GENERATED_MARK}: changes are lost when the file is generated again.\n\
             //\n\
             // Generated:  {}\n\
             // Generator:  {} {} (gen)\n\
             // Parser:     tla-rs {TLA_RS_COMMIT}\n\
             // Source:     {} (ultrastate {}, {state})\n\
             // Model:      {}\n\
             // Command:    {}\n\n",
            self.generated,
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION"),
            self.source,
            self.commit,
            self.model,
            self.command,
        )
    }

    /// The header of a Rust source file of a crate: the license, then [`Provenance::header`].
    #[must_use]
    pub fn rust_header(&self) -> String {
        format!("{LICENSE}//\n{}", self.header())
    }

    /// The header of a TOML file: [`Provenance::header`] with `#` comments.
    #[must_use]
    pub fn toml_header(&self) -> String {
        self.header().replace("// ", "# ").replace("//", "#")
    }
}
