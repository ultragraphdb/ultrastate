// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Full `Cargo.toml` and crate-root audit for generated Rust cores.

mod sweep_dep;
mod toml_scan;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::types::core_receipt::{
    crate_build_problems, parse_table_header, split_key_path, split_toml_kv,
};
use crate::utils::text_files::read_text;
use sweep_dep::SweepDepAttrs;
use toml_scan::{
    inline_has_workspace_true, is_forbidden_dep_table, logical_toml_lines, parse_inline_table,
    parse_string_array, resolve_edition, unquote_string,
};

/// Validated metadata extracted from a core crate's `Cargo.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AuditedManifest {
    edition: String,
    check_entry: PathBuf,
    edition_workspace: bool,
    has_explore_feature: bool,
    sweep_workspace: bool,
    sweep_path: Option<String>,
}

impl AuditedManifest {
    pub(crate) fn edition(&self) -> &str {
        &self.edition
    }

    pub(crate) fn check_entry(&self) -> &Path {
        &self.check_entry
    }

    pub(crate) const fn edition_workspace(&self) -> bool {
        self.edition_workspace
    }

    pub(crate) const fn has_explore_feature(&self) -> bool {
        self.has_explore_feature
    }

    pub(crate) const fn sweep_workspace(&self) -> bool {
        self.sweep_workspace
    }

    pub(crate) fn sweep_path(&self) -> Option<&str> {
        self.sweep_path.as_deref()
    }
}

#[derive(Default)]
struct ScanState {
    edition: Option<String>,
    edition_workspace: bool,
    package_name: Option<String>,
    autobins_false: bool,
    has_bin_check: bool,
    in_bin_block: bool,
    bin_block_has_name: bool,
    sweep: SweepDepAttrs,
    explore_enables_sweep: bool,
    expected_bin_path: &'static str,
    seen_tables: BTreeSet<String>,
    problems: Vec<String>,
}

impl ScanState {
    fn finish_bin_block(&mut self) {
        if self.in_bin_block && !self.bin_block_has_name {
            self.problems
                .push("`[[bin]]` entry is missing `name`".to_owned());
        }
        self.in_bin_block = false;
        self.bin_block_has_name = false;
    }
}

/// Audits `<crate_folder>/Cargo.toml` and crate root layout before invoking `rustc`.
pub(crate) fn audit_manifest(
    crate_folder: &Path,
    crate_name: &str,
    root: &Path,
    library: &Path,
) -> Result<AuditedManifest, Vec<String>> {
    let mut state = ScanState::default();
    match crate_build_problems(crate_folder, crate_name) {
        Ok(found) => state.problems.extend(found),
        Err(error) => state.problems.push(error.to_string()),
    }
    if !crate_folder.join("src/lib.rs").is_file() {
        state
            .problems
            .push(format!("Core `{crate_name}` is missing `src/lib.rs`"));
    }
    let has_check_rs = crate_folder.join("src/bin/check.rs").is_file();
    let has_check_main = crate_folder.join("src/bin/check/main.rs").is_file();
    let check_entry = match (has_check_rs, has_check_main) {
        (true, false) => "src/bin/check.rs",
        (false, true) => "src/bin/check/main.rs",
        (true, true) => {
            state.problems.push(format!(
                "Core `{crate_name}` must contain exactly one of `src/bin/check.rs` or `src/bin/check/main.rs`, not both"
            ));
            "src/bin/check.rs"
        }
        (false, false) => {
            state.problems.push(format!(
                "Core `{crate_name}` is missing `src/bin/check.rs` or `src/bin/check/main.rs`"
            ));
            "src/bin/check.rs"
        }
    };
    state.expected_bin_path = check_entry;
    let text = match read_text(&crate_folder.join("Cargo.toml")) {
        Ok(text) => text,
        Err(error) => {
            state.problems.push(error.to_string());
            return Err(state.problems);
        }
    };
    scan_manifest(&text, crate_name, &mut state);
    finalize_checks(crate_folder, library, crate_name, &mut state);
    let edition = resolve_edition(
        state.edition.as_deref(),
        state.edition_workspace,
        root,
        crate_name,
        &mut state.problems,
    );
    if state.problems.is_empty() {
        Ok(AuditedManifest {
            edition,
            check_entry: PathBuf::from(check_entry),
            edition_workspace: state.edition_workspace,
            has_explore_feature: state.sweep.seen && state.explore_enables_sweep,
            sweep_workspace: state.sweep.workspace_true,
            sweep_path: state.sweep.path,
        })
    } else {
        Err(state.problems)
    }
}

fn finalize_checks(crate_folder: &Path, library: &Path, crate_name: &str, state: &mut ScanState) {
    if state.package_name.as_deref() != Some(crate_name) {
        state.problems.push(format!(
            "Core `{crate_name}` Cargo.toml `[package].name` does not match `{crate_name}`"
        ));
    }
    if state.autobins_false && !state.has_bin_check {
        state.problems.push(format!(
            "Core `{crate_name}` sets `autobins = false` without `[[bin]] name = \"check\"`"
        ));
    }
    state.sweep.finalize(
        crate_folder,
        library,
        crate_name,
        state.explore_enables_sweep,
        &mut state.problems,
    );
}

fn scan_manifest(text: &str, crate_name: &str, state: &mut ScanState) {
    if text.contains("\"\"\"") || text.contains("'''") {
        state
            .problems
            .push("multiline strings are forbidden in core Cargo.toml".to_owned());
    }
    let mut section = String::new();
    for line in logical_toml_lines(text) {
        if let Some(header) = parse_table_header(&line) {
            state.finish_bin_block();
            section = header;
            if section == "[bin]" {
                state.in_bin_block = true;
            }
            check_table_header(&section, state);
            continue;
        }
        let Some((raw_key, raw_val)) = split_toml_kv(&line) else {
            continue;
        };
        let key = split_key_path(raw_key);
        handle_entry(&section, &key, raw_val, crate_name, state);
    }
    state.finish_bin_block();
}

fn check_table_header(section: &str, state: &mut ScanState) {
    let base = section
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(section);
    if !section.starts_with('[') && !state.seen_tables.insert(base.to_owned()) {
        state
            .problems
            .push(format!("duplicate table header `[{base}]`"));
    }
    if is_forbidden_dep_table(base) {
        state
            .problems
            .push(format!("forbidden dependency table `[{base}]`"));
    } else if let Some(dep) = base.strip_prefix("dependencies.") {
        let mut segs = dep.split('.');
        let first = segs.next().unwrap_or(dep);
        if first != "ultrastate_sweep" {
            state
                .problems
                .push(format!("forbidden dependency `{first}`"));
        } else if segs.next().is_some() {
            state
                .problems
                .push(format!("forbidden nested dependency table `[{base}]`"));
        } else {
            state.sweep.seen = true;
        }
    }
}

fn handle_entry(section: &str, key: &[String], val: &str, crate_name: &str, state: &mut ScanState) {
    match section {
        "" => handle_root_entry(key, val, crate_name, state),
        "package" => handle_package_entry(key, val, state),
        "dependencies" => handle_dep_entry(key, val, state),
        "features" => handle_feature_entry(key, val, state),
        "lib" => handle_lib_entry(key, val, crate_name, state),
        "[bin]" => handle_bin_entry(key, val, state),
        other => {
            if let Some(dep) = other.strip_prefix("dependencies.") {
                if dep == "ultrastate_sweep" {
                    state.sweep.handle_attr(key, val, &mut state.problems);
                }
            }
        }
    }
}

fn handle_root_entry(key: &[String], val: &str, crate_name: &str, state: &mut ScanState) {
    let Some(first) = key.first().map(String::as_str) else {
        return;
    };
    match first {
        "package" => dispatch_nested(key, val, state, handle_package_entry),
        "dependencies" => dispatch_nested(key, val, state, handle_dep_entry),
        "features" => dispatch_nested(key, val, state, handle_feature_entry),
        "lib" => {
            if key.len() > 1 {
                handle_lib_entry(&key[1..], val, crate_name, state);
            } else {
                for (k, v) in parse_inline_table(val) {
                    handle_lib_entry(&split_key_path(&k), &v, crate_name, state);
                }
            }
        }
        "dev-dependencies" | "build-dependencies" | "target" | "patch" | "replace" => {
            state
                .problems
                .push(format!("forbidden dependency key `{}`", key.join(".")));
        }
        _ => {}
    }
}

fn dispatch_nested(
    key: &[String],
    val: &str,
    state: &mut ScanState,
    handler: fn(&[String], &str, &mut ScanState),
) {
    if key.len() > 1 {
        handler(&key[1..], val, state);
    } else {
        for (k, v) in parse_inline_table(val) {
            handler(&split_key_path(&k), &v, state);
        }
    }
}

fn handle_package_entry(key: &[String], val: &str, state: &mut ScanState) {
    match key
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["name"] => state.package_name = unquote_string(val),
        ["edition"] => {
            if let Some(ed) = unquote_string(val) {
                state.edition = Some(ed);
            } else if inline_has_workspace_true(val) {
                state.edition_workspace = true;
            } else {
                state
                    .problems
                    .push(format!("invalid `[package].edition` value `{val}`"));
            }
        }
        ["edition", "workspace"] if val.trim() == "true" => state.edition_workspace = true,
        ["edition", "workspace"] => state.problems.push(format!(
            "invalid `[package].edition.workspace` value `{val}`"
        )),
        ["autobins"] if val.trim() == "false" => state.autobins_false = true,
        _ => {}
    }
}

fn handle_dep_entry(key: &[String], val: &str, state: &mut ScanState) {
    let Some(dep) = key.first().map(String::as_str) else {
        return;
    };
    if dep != "ultrastate_sweep" {
        state.problems.push(format!("forbidden dependency `{dep}`"));
        return;
    }
    state.sweep.seen = true;
    if key.len() == 1 {
        for (k, v) in parse_inline_table(val) {
            state
                .sweep
                .handle_attr(&split_key_path(&k), &v, &mut state.problems);
        }
    } else {
        state.sweep.handle_attr(&key[1..], val, &mut state.problems);
    }
}

fn handle_feature_entry(key: &[String], val: &str, state: &mut ScanState) {
    let Some(feature) = key.first().map(String::as_str) else {
        return;
    };
    let items = parse_string_array(val);
    let refs_sweep = items.iter().any(|s| {
        s == "ultrastate_sweep"
            || s == "dep:ultrastate_sweep"
            || s.starts_with("ultrastate_sweep/")
            || s.starts_with("ultrastate_sweep?/")
    });
    if feature == "default" {
        if refs_sweep || items.iter().any(|s| s == "explore") {
            state.problems.push(
                "`default` feature must not enable `explore` or `ultrastate_sweep`".to_owned(),
            );
        }
        return;
    }
    if feature == "explore" {
        if items
            .iter()
            .any(|s| s != "dep:ultrastate_sweep" && s != "ultrastate_sweep")
        {
            state
                .problems
                .push("feature `explore` may only enable `dep:ultrastate_sweep`".to_owned());
        }
        if refs_sweep {
            state.explore_enables_sweep = true;
        }
    } else if refs_sweep || items.iter().any(|s| s == "explore") {
        state.problems.push(format!(
            "only feature `explore` may enable `ultrastate_sweep`, not `{feature}`"
        ));
    }
}

fn handle_lib_entry(key: &[String], val: &str, crate_name: &str, state: &mut ScanState) {
    match key
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["proc-macro" | "proc_macro"] if val.trim() == "true" => state
            .problems
            .push("`[lib] proc-macro = true` is forbidden".to_owned()),
        ["crate-type" | "crate_type"]
            if parse_string_array(val).iter().any(|s| s == "proc-macro") =>
        {
            state
                .problems
                .push("`[lib] crate-type = [\"proc-macro\"]` is forbidden".to_owned())
        }
        ["path"] if unquote_string(val).as_deref() != Some("src/lib.rs") => state
            .problems
            .push(format!("non-standard `[lib].path`: `{val}`")),
        ["name"] if unquote_string(val).as_deref() != Some(crate_name) => state
            .problems
            .push(format!("non-standard `[lib].name`: `{val}`")),
        _ => {}
    }
}

fn handle_bin_entry(key: &[String], val: &str, state: &mut ScanState) {
    match key
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["name"] => {
            state.bin_block_has_name = true;
            if unquote_string(val).as_deref() == Some("check") {
                state.has_bin_check = true;
            } else {
                state
                    .problems
                    .push(format!("unexpected `[[bin]].name`: `{val}`"));
            }
        }
        ["path"] if unquote_string(val).as_deref() != Some(state.expected_bin_path) => state
            .problems
            .push(format!("non-standard `[[bin]].path`: `{val}`")),
        _ => {}
    }
}
