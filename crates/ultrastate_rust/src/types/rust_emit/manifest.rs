// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `Cargo.toml` for workspace or standalone generated cores (zero mandatory dependencies;
//! optional `ultrastate_sweep` strictly behind `[features] explore` for cluster crates).

use super::{ManifestMode, SweepDep};

const ULTRASTATE_GIT_URL: &str = "https://github.com/ultragraphdb/ultrastate.git";

pub(super) fn emit_manifest(crate_name: &str, mode: ManifestMode, sweep_dep: &SweepDep) -> String {
    let (features_sec, deps_sec) = sweep_sections(sweep_dep);
    match mode {
        ManifestMode::Workspace => format!(
            "[package]\n\
             name = \"{crate_name}\"\n\
             description = \"Generated no_std, zero-allocation core from Rocq Spec.v\"\n\
             edition.workspace = true\n\
             rust-version.workspace = true\n\
             version.workspace = true\n\
             license.workspace = true\n\
             autotests = false\n\
             publish = false\n\
             \n\
             {features_sec}{deps_sec}\n\
             [lints]\n\
             workspace = true\n"
        ),
        ManifestMode::Standalone => format!(
            "[workspace]\n\
             \n\
             [package]\n\
             name = \"{crate_name}\"\n\
             description = \"Generated no_std, zero-allocation core from Rocq Spec.v\"\n\
             edition = \"2021\"\n\
             rust-version = \"1.90\"\n\
             version = \"0.1.0\"\n\
             license = \"Apache-2.0\"\n\
             autotests = false\n\
             publish = false\n\
             \n\
             {features_sec}{deps_sec}\n\
             {STANDALONE_LINTS}"
        ),
    }
}

fn sweep_sections(sweep_dep: &SweepDep) -> (String, String) {
    match sweep_dep {
        SweepDep::None => (String::new(), "[dependencies]\n".to_owned()),
        SweepDep::Workspace => (
            "[features]\nexplore = [\"dep:ultrastate_sweep\"]\n\n".to_owned(),
            "[dependencies]\nultrastate_sweep = { workspace = true, optional = true }\n".to_owned(),
        ),
        SweepDep::Path(path) => {
            let escaped = path.replace('\\', "\\\\").replace('"', "\\\"");
            (
                "[features]\nexplore = [\"dep:ultrastate_sweep\"]\n\n".to_owned(),
                format!(
                    "[dependencies]\nultrastate_sweep = {{ path = \"{escaped}\", optional = true }}\n"
                ),
            )
        }
        SweepDep::Git { rev } => (
            "[features]\nexplore = [\"dep:ultrastate_sweep\"]\n\n".to_owned(),
            format!(
                "[dependencies]\nultrastate_sweep = {{ git = \"{ULTRASTATE_GIT_URL}\", rev = \"{rev}\", optional = true }}\n"
            ),
        ),
    }
}

const STANDALONE_LINTS: &str = "\
[lints.rust]\n\
bare_trait_objects = \"forbid\"\n\
deprecated_safe = { level = \"warn\", priority = -1 }\n\
unused_must_use = \"deny\"\n\
unused_results = \"deny\"\n\
missing_docs = \"deny\"\n\
\n\
[lints.clippy]\n\
all = { level = \"deny\", priority = -1 }\n\
infinite_iter = \"deny\"\n\
maybe_infinite_iter = \"deny\"\n\
todo = \"deny\"\n\
unimplemented = \"warn\"\n\
rc_buffer = \"deny\"\n\
mutex_atomic = \"deny\"\n\
await_holding_lock = \"deny\"\n\
await_holding_refcell_ref = \"deny\"\n\
trivially_copy_pass_by_ref = \"deny\"\n\
needless_pass_by_value = \"deny\"\n\
large_types_passed_by_value = \"deny\"\n\
let_underscore_must_use = \"deny\"\n\
allow_attributes = \"deny\"\n\
allow_attributes_without_reason = \"deny\"\n\
wildcard_enum_match_arm = \"deny\"\n\
let_underscore_untyped = \"deny\"\n\
shadow_unrelated = \"deny\"\n\
cast_lossless = \"deny\"\n\
cast_sign_loss = \"deny\"\n\
cast_possible_wrap = \"deny\"\n\
unwrap_used = \"deny\"\n\
expect_used = \"deny\"\n\
panic = \"deny\"\n\
too_many_lines = \"deny\"\n\
partial_pub_fields = \"deny\"\n\
exhaustive_structs = \"deny\"\n";
