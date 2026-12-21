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

/// The attribute of a crate whose `Int` is `i32` itself and which converts one.
const SAME_INT: &str = "#![expect(\n    clippy::useless_conversion,\n    reason = \"a field is read \
                        with `i32::from`, whatever integer `Int` is\"\n)]\n\n";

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

    /// The documentation and attributes of `src/lib.rs`.
    pub(crate) fn crate_doc(&self) -> String {
        let text = format!(
            "{}, generated from `{}.tla`: its types, `step` and `init_node`. `no_std`, no heap, \
             no `unsafe`, and no implicit panic: a function is read through `at`, written \
             through `at_mut`, and every integer is stored as `Int` and computed in `{}`. The \
             tests of the crate that explores it hold `step` to the specification's `Step`.",
            self.subject().title(),
            self.source_module(),
            self.compute_type()
        );
        let cluster = self.cluster_doc();
        let cluster = if cluster.is_empty() {
            cluster
        } else {
            "//!\n".to_owned() + &inner_doc(&cluster)
        };
        let omitted = if self.omitted.is_empty() {
            String::new()
        } else {
            "//!\n".to_owned() + &inner_doc(&self.omitted.join(" "))
        };
        let same = if self.int_type() == "i32" && self.one_file().contains("i32::from(") {
            SAME_INT
        } else {
            ""
        };
        inner_doc(&text) + &cluster + &omitted + CRATE_ATTRIBUTES + same
    }

    /// The paragraph of the crate's documentation on the cluster; empty without one.
    fn cluster_doc(&self) -> String {
        let Some(cluster) = self.cluster() else {
            return String::new();
        };
        let ticked = |names: &[String]| {
            names
                .iter()
                .map(|n| format!("`{n}`"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut text = format!(
            "The crate holds the cluster of `{}.tla` too: its state `{}`, the initial state \
             `init`, the actions of a state, and the step `next`.",
            cluster.source_module(),
            cluster.name()
        );
        match cluster.claims() {
            [] => {}
            [one] => text.push_str(&format!(" The invariant `{one}` is a method of the state.")),
            many => text.push_str(&format!(
                " The invariants {} are methods of the state.",
                ticked(many)
            )),
        }
        if !cluster.left().is_empty() {
            text.push_str(&format!(
                " The checks decide {}, which the crate does not.",
                ticked(cluster.left())
            ));
        }
        text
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

    /// Every item in one file: constants and aliases, types, functions, the cluster, then the
    /// local events and the helpers.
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
        if let Some(cluster) = self.cluster() {
            for t in cluster.types() {
                add(t.def());
                for (_, code) in t.impls() {
                    add(code);
                }
            }
            add(cluster.state());
            if let Some((_, events)) = cluster.events() {
                add(events);
            }
            for (_, code) in cluster.impls() {
                add(code);
            }
        }
        for (_, code) in local.into_iter().chain(self.helpers()) {
            add(code);
        }
        out
    }
}
