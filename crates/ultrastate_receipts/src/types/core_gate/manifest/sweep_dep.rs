// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Validation rules for the optional `ultrastate_sweep` dependency behind `[features] explore`.

use std::path::Path;

use super::toml_scan::unquote_string;

/// Canonical upstream repository URL allowed for pinned `ultrastate_sweep` git dependencies.
pub(super) const ULTRASTATE_GIT_URL: &str = "https://github.com/ultragraphdb/ultrastate.git";

/// Parsed source selector attributes on `[dependencies.ultrastate_sweep]`.
#[derive(Default)]
pub(super) struct SweepDepAttrs {
    pub(super) seen: bool,
    pub(super) optional_true: bool,
    pub(super) workspace_true: bool,
    pub(super) path: Option<String>,
    pub(super) git: Option<String>,
    pub(super) rev: Option<String>,
}

impl SweepDepAttrs {
    /// Records one attribute under `[dependencies.ultrastate_sweep]`.
    pub(super) fn handle_attr(&mut self, key: &[String], val: &str, problems: &mut Vec<String>) {
        match key
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice()
        {
            ["optional"] if val.trim() == "true" => self.optional_true = true,
            ["optional"] => {
                problems.push("dependency `ultrastate_sweep` must be `optional = true`".to_owned());
            }
            ["workspace"] if val.trim() == "true" => self.workspace_true = true,
            ["workspace"] => {
                problems.push("invalid `workspace` attribute on `ultrastate_sweep`".to_owned());
            }
            ["path"] => match unquote_string(val) {
                Some(p) => self.path = Some(p),
                None => problems.push(format!(
                    "invalid `path` attribute `{val}` on `ultrastate_sweep`"
                )),
            },
            ["git"] => match unquote_string(val) {
                Some(g) => self.git = Some(g),
                None => problems.push(format!(
                    "invalid `git` attribute `{val}` on `ultrastate_sweep`"
                )),
            },
            ["rev"] => match unquote_string(val) {
                Some(r) => self.rev = Some(r),
                None => problems.push(format!(
                    "invalid `rev` attribute `{val}` on `ultrastate_sweep`"
                )),
            },
            ["package" | "registry" | "branch" | "tag"] => problems.push(format!(
                "forbidden attribute `{}` on `ultrastate_sweep`",
                key[0]
            )),
            other => problems.push(format!(
                "forbidden attribute `{}` on `ultrastate_sweep`",
                other.join(".")
            )),
        }
    }

    /// Validates `ultrastate_sweep` source selectors against `crate_folder` and `library`.
    pub(super) fn finalize(
        &self,
        crate_folder: &Path,
        library: &Path,
        crate_name: &str,
        explore_enables_sweep: bool,
        problems: &mut Vec<String>,
    ) {
        if !self.seen {
            return;
        }
        if !self.optional_true {
            problems.push("dependency `ultrastate_sweep` must be `optional = true`".to_owned());
        } else if !explore_enables_sweep {
            problems.push(format!(
                "Core `{crate_name}` declares optional `ultrastate_sweep` without `[features] explore`"
            ));
        }
        let sources = usize::from(self.workspace_true)
            + usize::from(self.path.is_some())
            + usize::from(self.git.is_some());
        if sources > 1 {
            problems.push(
                "`ultrastate_sweep` may specify only one of `workspace`, `path`, or `git`"
                    .to_owned(),
            );
            return;
        }
        if self.rev.is_some() && self.git.is_none() {
            problems.push("`ultrastate_sweep` sets `rev` without `git`".to_owned());
            return;
        }
        if let Some(url) = &self.git {
            validate_git_source(url, self.rev.as_deref(), problems);
        } else if let Some(rel) = &self.path {
            validate_path_source(crate_folder, library, rel, problems);
        } else if !self.workspace_true {
            problems.push(
                "`ultrastate_sweep` must use `workspace = true`, UltraState `path`, or pinned UltraState `git` + 40-hex `rev`"
                    .to_owned(),
            );
        }
    }
}

fn validate_git_source(url: &str, rev: Option<&str>, problems: &mut Vec<String>) {
    if url != ULTRASTATE_GIT_URL {
        problems.push(format!(
            "forbidden `git` URL `{url}` on `ultrastate_sweep` (must be `{ULTRASTATE_GIT_URL}`)"
        ));
    }
    match rev {
        Some(sha)
            if sha.len() == 40
                && sha
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) => {}
        Some(sha) => problems.push(format!(
            "`ultrastate_sweep` `rev` `{sha}` must be a 40-character lowercase hex commit SHA"
        )),
        None => problems.push(
            "`ultrastate_sweep` `git` dependency requires a 40-character lowercase hex `rev`"
                .to_owned(),
        ),
    }
}

fn validate_path_source(
    crate_folder: &Path,
    library: &Path,
    rel: &str,
    problems: &mut Vec<String>,
) {
    let Some(expected) = library
        .parent()
        .and_then(Path::parent)
        .map(|root| root.join("crates/ultrastate_sweep"))
    else {
        problems.push(
            "`ultrastate_sweep` `path` cannot be validated without a sibling `crates/ultrastate_sweep` beside `--library`"
                .to_owned(),
        );
        return;
    };
    let Ok(expected_canon) = expected.canonicalize() else {
        problems.push(format!(
            "`ultrastate_sweep` `path` `{rel}` cannot be accepted: expected `{}` does not exist",
            expected.display()
        ));
        return;
    };
    let Ok(actual_canon) = crate_folder.join(rel).canonicalize() else {
        problems.push(format!(
            "`ultrastate_sweep` `path` `{rel}` does not exist or cannot be resolved"
        ));
        return;
    };
    if actual_canon != expected_canon {
        problems.push(format!(
            "forbidden `ultrastate_sweep` `path` `{rel}` (must resolve to `{}`)",
            expected_canon.display()
        ));
    }
}
