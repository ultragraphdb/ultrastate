// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Staged crate copying, standalone `Cargo.toml` rewriting, and explorer execution.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::{create_dir, ClusterWorkspace};
use crate::types::core_gate::manifest::{audit_manifest, AuditedManifest};
use crate::types::core_receipt::{parse_table_header, split_toml_kv, strip_toml_line};
use crate::types::rocq_gate::Outcome;
use crate::utils::hash::{files_below, posix_relative};
use crate::utils::text_files::read_text;
use crate::{Job, ReceiptError, Runner};

/// Copies `Text.v` into `<ws>/states_work/` and runs either `--explorer` or a staged Cargo build.
#[expect(
    clippy::too_many_arguments,
    reason = "stages Text.v and optional crate copy then runs explorer or cargo under caps"
)]
pub(in crate::types::cluster_gate) fn stage_and_run_explorer(
    ws: &ClusterWorkspace,
    build_root: &Path,
    root: &Path,
    library: &Path,
    crate_folder: &Path,
    crate_name: &str,
    text_v_path: &Path,
    cargo: &OsString,
    explorer: Option<&OsString>,
    runner: Runner,
) -> Result<Option<Outcome>, ReceiptError> {
    ws.clear_sub("states_work")?;
    let states_work = ws.states_work_dir();
    let dst_text = states_work.join("Text.v");
    let _cp = std::fs::copy(text_v_path, &dst_text).map_err(|e| ReceiptError::io(&dst_text, &e))?;
    let abs_states = abs_path(&states_work);

    let job = if let Some(prog) = explorer {
        Job::new(prog.clone(), ws.root())
            .arg(&abs_states)
            .arg("states")
    } else {
        let staged = match stage_crate_copy(build_root, root, library, crate_folder, crate_name)? {
            Ok(dir) => dir,
            Err(outcome) => return Ok(Some(outcome)),
        };
        let target_dir = abs_path(&build_root.join("cargo-target"));
        let manifest_path = abs_path(&staged.join("Cargo.toml"));
        Job::new(cargo.clone(), ws.root()).args([
            "run",
            "--release",
            "--features",
            "explore",
            "--bin",
            "check",
            "--target-dir",
            &target_dir.to_string_lossy(),
            "--manifest-path",
            &manifest_path.to_string_lossy(),
            "--",
            &abs_states.to_string_lossy(),
            "states",
        ])
    };
    let mut result = None;
    runner.run(vec![((), job)], |(), report| {
        let text = String::from_utf8_lossy(report.output());
        if let Some(fail) = Outcome::of_failure(report.end(), &text) {
            ws.keep_output("explorer", report.output())?;
            result = Some(fail);
        }
        Ok(Vec::new())
    })?;
    Ok(result)
}

fn stage_crate_copy(
    build_root: &Path,
    root: &Path,
    library: &Path,
    crate_folder: &Path,
    crate_name: &str,
) -> Result<Result<PathBuf, Outcome>, ReceiptError> {
    let audited = match audit_manifest(crate_folder, crate_name, root, library) {
        Ok(m) => m,
        Err(problems) => return Ok(Err(Outcome::Refused(problems.join("; ")))),
    };
    if !audited.has_explore_feature() {
        return Ok(Err(Outcome::Refused(format!(
            "Core `{crate_name}` does not declare `[features] explore` with optional `ultrastate_sweep`"
        ))));
    }
    let staged = build_root.join("explorer_src").join(crate_name);
    if staged.exists() {
        std::fs::remove_dir_all(&staged).map_err(|e| ReceiptError::io(&staged, &e))?;
    }
    create_dir(&staged)?;
    let raw_toml = read_text(&crate_folder.join("Cargo.toml"))?;
    let rewritten = rewrite_staged_manifest(&raw_toml, &audited, crate_folder, root, library)?;
    std::fs::write(staged.join("Cargo.toml"), rewritten)
        .map_err(|e| ReceiptError::io(&staged.join("Cargo.toml"), &e))?;
    for lock_src in [crate_folder.join("Cargo.lock"), root.join("Cargo.lock")] {
        if lock_src.is_file() {
            let dst = staged.join("Cargo.lock");
            let _c = std::fs::copy(&lock_src, &dst).map_err(|e| ReceiptError::io(&dst, &e))?;
            break;
        }
    }
    let src_dir = crate_folder.join("src");
    for file in files_below(&src_dir)? {
        let rel = posix_relative(&file, &src_dir);
        let dst = staged.join("src").join(rel);
        create_dir(dst.parent().unwrap_or(&staged))?;
        let _c = std::fs::copy(&file, &dst).map_err(|e| ReceiptError::io(&dst, &e))?;
    }
    Ok(Ok(staged))
}

/// Rewrites a staged crate's `Cargo.toml` so it builds as a standalone workspace root under
/// `<build>/explorer_src/<crate>/`, preserving workspace-inherited package fields and rewriting
/// any relative `ultrastate_sweep` path to its canonical location.
pub(in crate::types::cluster_gate) fn rewrite_staged_manifest(
    raw: &str,
    audited: &AuditedManifest,
    crate_folder: &Path,
    root: &Path,
    library: &Path,
) -> Result<String, ReceiptError> {
    let had_ws = has_workspace_section(raw);
    let inherits =
        audited.sweep_workspace() || audited.edition_workspace() || has_workspace_inheritance(raw);
    let body = strip_workspace_lints(raw);
    let body = if let Some(rel) = audited.sweep_path() {
        if !Path::new(rel).is_absolute() {
            let canon = crate_folder
                .join(rel)
                .canonicalize()
                .map_err(|e| ReceiptError::io(&crate_folder.join(rel), &e))?;
            rewrite_sweep_path_in_deps(&body, rel, &canon)
        } else {
            body
        }
    } else {
        body
    };
    if had_ws {
        return Ok(body);
    }
    let mut header = String::from("[workspace]\n\n");
    if inherits {
        let pkg_lines = read_workspace_package_lines(root, audited.edition());
        if !pkg_lines.is_empty() {
            header.push_str("[workspace.package]\n");
            for line in pkg_lines {
                header.push_str(&line);
                header.push('\n');
            }
            header.push('\n');
        }
        if audited.sweep_workspace() {
            let sweep_canon = library
                .parent()
                .and_then(Path::parent)
                .map(|r| r.join("crates/ultrastate_sweep"))
                .and_then(|p| p.canonicalize().ok())
                .ok_or_else(|| {
                    ReceiptError::invalid(
                        "workspace `ultrastate_sweep` requires sibling `crates/ultrastate_sweep` beside `--library`",
                    )
                })?;
            header.push_str(&format!(
                "[workspace.dependencies]\nultrastate_sweep = {{ path = \"{}\" }}\n\n",
                toml_escape_path(&sweep_canon)
            ));
        }
    }
    Ok(format!("{header}{body}"))
}

fn has_workspace_section(raw: &str) -> bool {
    let mut multiline = None;
    raw.lines().any(|line| {
        let clean = strip_toml_line(line, &mut multiline);
        parse_table_header(clean.trim()).as_deref() == Some("workspace")
    })
}

fn has_workspace_inheritance(raw: &str) -> bool {
    let mut multiline = None;
    raw.lines().any(|line| {
        let clean = strip_toml_line(line, &mut multiline);
        let trimmed = clean.trim();
        trimmed.contains(".workspace") || trimmed.contains("workspace = true")
    })
}

fn strip_workspace_lints(raw: &str) -> String {
    let mut blocks: Vec<(Option<String>, Vec<String>)> = Vec::new();
    let mut multiline = None;
    let mut cur_header = None;
    let mut cur_lines = Vec::new();
    for line in raw.lines() {
        let clean = strip_toml_line(line, &mut multiline);
        if let Some(hdr) = parse_table_header(clean.trim()) {
            blocks.push((cur_header.take(), std::mem::take(&mut cur_lines)));
            cur_header = Some(hdr);
        }
        cur_lines.push(line.to_owned());
    }
    blocks.push((cur_header, cur_lines));

    let mut out = Vec::new();
    for (hdr, lines) in blocks {
        let drop_block = hdr.as_deref() == Some("lints")
            && lines.iter().skip(1).any(|l| {
                let mut ml = None;
                let c = strip_toml_line(l, &mut ml);
                split_toml_kv(c.trim())
                    .is_some_and(|(k, v)| k.trim() == "workspace" && v.trim() == "true")
            });
        if !drop_block {
            out.extend(lines);
        }
    }
    let joined = out.join("\n");
    if raw.ends_with('\n') && !joined.ends_with('\n') {
        format!("{joined}\n")
    } else {
        joined
    }
}

fn read_workspace_package_lines(root: &Path, fallback_edition: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut has_edition = false;
    let mut has_version = false;
    if let Ok(text) = read_text(&root.join("Cargo.toml")) {
        let mut multiline = None;
        let mut section = String::new();
        for raw in text.lines() {
            let clean = strip_toml_line(raw, &mut multiline);
            let trimmed = clean.trim();
            if let Some(hdr) = parse_table_header(trimmed) {
                section = hdr;
                continue;
            }
            if section == "workspace.package" {
                if let Some((k, _)) = split_toml_kv(trimmed) {
                    let key = k.trim();
                    if key == "edition" {
                        has_edition = true;
                    } else if key == "version" {
                        has_version = true;
                    }
                    lines.push(trimmed.to_owned());
                }
            }
        }
    }
    if !has_edition {
        lines.push(format!("edition = \"{fallback_edition}\""));
    }
    if !has_version {
        lines.push("version = \"0.1.0\"".to_owned());
    }
    lines
}

fn rewrite_sweep_path_in_deps(raw: &str, rel: &str, canon: &Path) -> String {
    let escaped = toml_escape_path(canon);
    let mut section = String::new();
    let mut multiline = None;
    let mut lines = Vec::new();
    let mut replaced = false;
    for line in raw.lines() {
        let clean = strip_toml_line(line, &mut multiline);
        if let Some(hdr) = parse_table_header(clean.trim()) {
            section = hdr;
            lines.push(line.to_owned());
            continue;
        }
        let target = !replaced
            && ((section == "dependencies.ultrastate_sweep" && clean.trim().starts_with("path"))
                || (section == "dependencies" && clean.contains("ultrastate_sweep")));
        if target {
            if let Some(updated) = replace_path_value(line, rel, &escaped) {
                replaced = true;
                lines.push(updated);
                continue;
            }
        }
        lines.push(line.to_owned());
    }
    let joined = lines.join("\n");
    if raw.ends_with('\n') && !joined.ends_with('\n') {
        format!("{joined}\n")
    } else {
        joined
    }
}

fn replace_path_value(line: &str, rel: &str, escaped_canon: &str) -> Option<String> {
    let mut idx = 0usize;
    while let Some(pos) = line[idx..].find("path") {
        let abs_pos = idx + pos;
        let prev_ok = abs_pos == 0
            || !line.as_bytes()[abs_pos - 1].is_ascii_alphanumeric()
                && line.as_bytes()[abs_pos - 1] != b'_';
        let after_kw = abs_pos + 4;
        if prev_ok {
            let rest = &line[after_kw..];
            let eq_ws = rest.len() - rest.trim_start().len();
            if let Some(after_eq) = rest[eq_ws..].strip_prefix('=') {
                let val_ws = after_eq.len() - after_eq.trim_start().len();
                let val = &after_eq[val_ws..];
                for quote in ['"', '\''] {
                    let needle = format!("{quote}{rel}{quote}");
                    if val.starts_with(&needle) {
                        let start = after_kw + eq_ws + 1 + val_ws;
                        let end = start + needle.len();
                        let replacement = format!("\"{escaped_canon}\"");
                        return Some(format!("{}{}{}", &line[..start], replacement, &line[end..]));
                    }
                }
            }
        }
        idx = after_kw;
    }
    None
}

fn toml_escape_path(path: &Path) -> String {
    path.display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}

fn abs_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    path.canonicalize()
        .or_else(|_| std::env::current_dir().map(|cwd| cwd.join(path)))
        .unwrap_or_else(|_| path.to_path_buf())
}
