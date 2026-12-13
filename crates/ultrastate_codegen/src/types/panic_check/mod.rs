// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod panic_check_compile;
mod panic_check_scan;

use std::path::{Path, PathBuf};

use crate::GenError;

/// The release-object panic check. It compiles a crate as the release profile does
/// (`opt-level=3`, one codegen unit, `panic=abort`, no debug assertions), then a probe crate
/// whose `#[inline(never)]` functions call the crate's API. `rustc` emits a small function only
/// where a caller inlines it, so the probe's object holds what the crate's own object lacks. The
/// check refuses the two objects if either references a panic helper: `core::panicking`,
/// `panic_bounds_check` or a `*_fail` helper.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanicCheck {
    out_dir: PathBuf,
    target: Option<String>,
}

impl PanicCheck {
    /// A check that writes its objects to `out_dir`, for the host.
    #[must_use]
    pub fn new(out_dir: &Path) -> Self {
        Self {
            out_dir: out_dir.to_path_buf(),
            target: None,
        }
    }

    /// The check for the target `target`, such as `thumbv7em-none-eabihf`.
    #[must_use]
    pub fn with_target(mut self, target: &str) -> Self {
        self.target = Some(target.to_owned());
        self
    }

    /// The probe of a generated node crate named `crate_name`: it calls `step`, `init_node`,
    /// and `Message`'s `index` and `from_index`.
    #[must_use]
    pub fn node_probe(crate_name: &str) -> String {
        format!(
            "#![no_std]\nuse {crate_name}::{{init_node, step, Event, Message, Node, NodeOut}};\n\
             #[inline(never)]\npub fn probe_step(s: Node, e: Event) -> NodeOut {{\n    step(s, e)\n}}\n\
             #[inline(never)]\npub fn probe_init(p: i32) -> Node {{\n    init_node(p)\n}}\n\
             #[inline(never)]\npub fn probe_index(m: Message) -> Option<usize> {{\n    m.index()\n}}\n\
             #[inline(never)]\npub fn probe_from_index(i: usize) -> Option<Message> {{\n    Message::from_index(i)\n}}\n"
        )
    }

    /// Compiles the crate `crate_name` at `lib_rs` and the probe source `probe`, which uses it,
    /// and checks both objects.
    ///
    /// # Errors
    /// - [`GenError::PanicPath`] naming each panic helper an object references;
    /// - [`GenError::Io`] when `rustc` does not run or does not compile a crate.
    pub fn check(&self, lib_rs: &Path, crate_name: &str, probe: &str) -> Result<(), GenError> {
        for object in self.compile(lib_rs, crate_name, probe)? {
            let bytes = std::fs::read(&object).map_err(|error| GenError::io(&object, &error))?;
            let helpers = Self::scan(&bytes);
            if !helpers.is_empty() {
                return Err(GenError::PanicPath { object, helpers });
            }
        }
        Ok(())
    }
}
