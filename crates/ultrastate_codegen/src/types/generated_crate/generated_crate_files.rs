// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::layout::Layout;
use crate::utils::texts::CRATE_ATTRIBUTES;
use crate::utils::wrap::inner_doc;
use crate::{GeneratedCrate, GeneratedFile};

/// The name of the constant of the local events, which the single file holds last.
const LOCAL_EVENT: &str = "LOCAL_EVENT";

impl GeneratedCrate {
    /// The crate named `crate_name`: its manifest, and `src/lib.rs` with its modules. Each
    /// body lacks the provenance header.
    #[must_use]
    pub fn crate_files(&self, crate_name: &str) -> Vec<GeneratedFile> {
        let mut files = vec![GeneratedFile::new("Cargo.toml", self.manifest(crate_name))];
        if self.is_multiple() {
            for (path, body) in Layout::new(self).files() {
                files.push(GeneratedFile::new(
                    std::path::Path::new("src").join(path),
                    body,
                ));
            }
        } else {
            let body = self.crate_doc() + &self.one_file();
            files.push(GeneratedFile::new("src/lib.rs", body));
        }
        files
    }

    /// The crate's items as one file outside a crate, below the provenance header.
    #[must_use]
    pub fn core_file(&self) -> String {
        format!(
            "//! {}: types, `step` and `init_node` from {}.tla.\n\n{}",
            self.subject().short(),
            self.source_module(),
            self.one_file()
        )
    }

    /// The documentation and attributes of `src/lib.rs`.
    pub(crate) fn crate_doc(&self) -> String {
        let text = format!(
            "{}, generated from `{}.tla`: its types, `step` and `init_node`. `no_std`, no heap, \
             no `unsafe`, and no implicit panic: a function is read through `at`, written \
             through `get_mut`, and every integer is stored as `Int` and computed in `i32`. The \
             tests of the crate that explores it hold `step` to the specification's `Step`.",
            self.subject().title(),
            self.source_module()
        );
        inner_doc(&text) + CRATE_ATTRIBUTES
    }

    /// The manifest of the crate named `crate_name`, below its header.
    fn manifest(&self, crate_name: &str) -> String {
        format!(
            "[package]\nname = \"{crate_name}\"\ndescription = \"{}, generated from {}.tla: \
             no_std, no heap, no unsafe\"\nedition.workspace = true\nrust-version.workspace = \
             true\nversion.workspace = true\nlicense = \"Apache-2.0\"\npublish = false\n\n\
             [lints]\nworkspace = true\n",
            self.subject().plain_title(),
            self.source_module()
        )
    }

    /// Every item in one file: constants and aliases, types, functions, then the local events
    /// and the helpers.
    fn one_file(&self) -> String {
        let mut out = String::new();
        let mut add = |code: &str| {
            out.push_str(code);
            out.push('\n');
        };
        let (local, others): (Vec<_>, Vec<_>) =
            self.constants().iter().partition(|(n, _)| n == LOCAL_EVENT);
        for (_, code) in others.into_iter().chain(self.aliases()) {
            add(code);
        }
        for t in self.types() {
            add(t.def());
            for (_, code) in t.impls() {
                add(code);
            }
        }
        for f in self.functions() {
            add(f.code());
        }
        for (_, code) in local.into_iter().chain(self.helpers()) {
            add(code);
        }
        out
    }
}
