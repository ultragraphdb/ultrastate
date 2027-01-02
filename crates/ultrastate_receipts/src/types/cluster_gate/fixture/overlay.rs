// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Fixture layer merging and covering-directory file loading for `ClusterGate`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::utils::hash::{files_below, posix_relative};
use crate::utils::text_files::read_text;
use crate::ReceiptError;

pub(super) type FileMap = BTreeMap<String, Vec<u8>>;
pub(super) type CoveringMap = (Vec<String>, FileMap);

pub(super) struct PartitionedFiles {
    pub(super) hand: FileMap,
    pub(super) covering: FileMap,
    pub(super) states: FileMap,
}

#[derive(Default)]
pub(super) struct FixtureOverlay {
    pub(super) spec_dir: Option<PathBuf>,
    pub(super) files: FileMap,
    pub(super) states_text_v: Option<PathBuf>,
    pub(super) spec_override: Option<PathBuf>,
    pub(super) exec_override: Option<PathBuf>,
}

impl FixtureOverlay {
    pub(super) fn partition_files(&self) -> PartitionedFiles {
        // When a fixture layer supplies `covering/`, ignore `lemmas/` (kept for sibling CoreGate).
        let has_covering = self.files.keys().any(|k| k.starts_with("covering/"));
        let mut hand = BTreeMap::new();
        let mut covering = BTreeMap::new();
        let mut states = BTreeMap::new();
        for (rel, bytes) in &self.files {
            if let Some(name) = rel.strip_prefix("hand/") {
                if name.ends_with(".v") {
                    let _h = hand.insert(name.to_owned(), bytes.clone());
                }
            } else if let Some(name) = if has_covering {
                rel.strip_prefix("covering/")
            } else {
                rel.strip_prefix("lemmas/")
            } {
                if name == "files.txt" || name.ends_with(".v") {
                    let _c = covering.insert(name.to_owned(), bytes.clone());
                }
            } else if let Some(name) = rel.strip_prefix("states/") {
                let _s = states.insert(name.to_owned(), bytes.clone());
            }
        }
        PartitionedFiles {
            hand,
            covering,
            states,
        }
    }
}

pub(super) fn collect_fixture_layers(
    root: &Path,
    folder: &Path,
    visited: &mut BTreeSet<PathBuf>,
    overlay: &mut FixtureOverlay,
) -> Result<(), ReceiptError> {
    let canon = folder
        .canonicalize()
        .map_err(|error| ReceiptError::io(folder, &error))?;
    if !visited.insert(canon) {
        return Err(ReceiptError::invalid(format!(
            "cycle in fixture.txt `base` at {}",
            folder.display()
        )));
    }
    let meta = read_text(&folder.join("fixture.txt"))?;
    let (base_name, spec_rel, extra_files) = parse_fixture_meta(root, folder, &meta);
    if let Some(base) = base_name {
        let parent = folder.parent().unwrap_or(root).join(base);
        collect_fixture_layers(root, &parent, visited, overlay)?;
    }
    if let Some(rel) = spec_rel {
        overlay.spec_dir = Some(resolve_relative(root, folder, &rel));
    }
    for candidate in extra_files {
        if let Some(fname) = candidate.file_name().and_then(|n| n.to_str()) {
            if fname == "Text.v" {
                overlay.states_text_v = Some(candidate.clone());
            }
            if candidate.is_file() {
                let bytes = std::fs::read(&candidate)
                    .map_err(|error| ReceiptError::io(&candidate, &error))?;
                let _s = overlay.files.insert(format!("states/{fname}"), bytes);
            }
        }
    }
    for path in files_below(folder)? {
        let rel = posix_relative(&path, folder);
        if rel == "Spec.v" {
            overlay.spec_override = Some(path.clone());
        } else if rel == "Exec.v" {
            overlay.exec_override = Some(path.clone());
        } else if rel == "states/Text.v" {
            overlay.states_text_v = Some(path.clone());
        }
        let bytes = std::fs::read(&path).map_err(|error| ReceiptError::io(&path, &error))?;
        let _prev = overlay.files.insert(rel, bytes);
    }
    Ok(())
}

fn parse_fixture_meta(
    root: &Path,
    folder: &Path,
    meta: &str,
) -> (Option<String>, Option<String>, Vec<PathBuf>) {
    let mut base_name = None;
    let mut spec_rel = None;
    let mut extra_files = Vec::new();
    for raw in meta.lines() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let Some((kw, rest)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let val = rest.trim();
        match kw {
            "base" => base_name = Some(val.to_owned()),
            "spec" => spec_rel = Some(val.to_owned()),
            "file" => extra_files.push(resolve_relative(root, folder, val)),
            _ => {}
        }
    }
    (base_name, spec_rel, extra_files)
}

pub(super) fn resolve_fixture_spec_exec(
    root: &Path,
    overlay: &FixtureOverlay,
) -> Result<(PathBuf, PathBuf), ReceiptError> {
    let spec_path = if let Some(p) = &overlay.spec_override {
        p.clone()
    } else if let Some(dir) = &overlay.spec_dir {
        pick_spec_file(dir, "Spec.v")?
    } else {
        return Err(ReceiptError::invalid(format!(
            "fixture under {} is missing `Spec.v`",
            root.display()
        )));
    };
    let exec_path = if let Some(p) = &overlay.exec_override {
        p.clone()
    } else if let Some(dir) = &overlay.spec_dir {
        pick_spec_file(dir, "Exec.v")?
    } else {
        return Err(ReceiptError::invalid("fixture is missing `Exec.v`"));
    };
    Ok((spec_path, exec_path))
}

fn pick_spec_file(dir: &Path, name: &str) -> Result<PathBuf, ReceiptError> {
    for candidate in [
        dir.join(name),
        dir.join("out").join(name),
        dir.join("rocq/out").join(name),
        dir.join("rocq").join(name),
    ] {
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(ReceiptError::invalid(format!(
        "cannot locate `{name}` under {}",
        dir.display()
    )))
}

fn resolve_relative(root: &Path, folder: &Path, rel: &str) -> PathBuf {
    let local = folder.join(rel);
    if local.exists() {
        local
    } else {
        root.join(rel)
    }
}

pub(super) fn resolve_covering_dir(files_dir: &Path) -> Result<PathBuf, ReceiptError> {
    let nested = files_dir.join("covering");
    if nested.is_dir() {
        return Ok(nested);
    }
    if files_dir.join("files.txt").is_file() {
        return Ok(files_dir.to_path_buf());
    }
    Err(ReceiptError::invalid(format!(
        "no `covering/files.txt` found under {}",
        files_dir.display()
    )))
}

pub(super) fn resolve_text_v_path(files_dir: &Path) -> Option<PathBuf> {
    for rel in ["states/Text.v", "Text.v"] {
        let candidate = files_dir.join(rel);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub(super) fn load_covering_from_dir(dir: &Path) -> Result<CoveringMap, ReceiptError> {
    let mut raw = BTreeMap::new();
    let list_path = dir.join("files.txt");
    let list_bytes =
        std::fs::read(&list_path).map_err(|error| ReceiptError::io(&list_path, &error))?;
    let _l = raw.insert("files.txt".to_owned(), list_bytes);
    for (rel, bytes) in read_v_map(dir)? {
        let _v = raw.insert(rel, bytes);
    }
    parse_covering_map(&raw)
}

pub(super) fn parse_covering_map(
    raw: &BTreeMap<String, Vec<u8>>,
) -> Result<CoveringMap, ReceiptError> {
    let list_bytes = raw
        .get("files.txt")
        .ok_or_else(|| ReceiptError::invalid("covering directory is missing `files.txt`"))?;
    let list_text = String::from_utf8(list_bytes.clone())
        .map_err(|_| ReceiptError::invalid("covering `files.txt` is not UTF-8"))?;
    let mut order = Vec::new();
    let mut seen_lower = BTreeSet::new();
    for line in list_text.lines() {
        let name = line.trim();
        if name.is_empty() || name.starts_with('#') {
            continue;
        }
        validate_covering_name(name, &mut seen_lower)?;
        if !raw.contains_key(name) {
            return Err(ReceiptError::invalid(format!(
                "covering `files.txt` names missing file `{name}`"
            )));
        }
        order.push(name.to_owned());
    }
    let mut files = BTreeMap::new();
    for name in &order {
        if let Some(bytes) = raw.get(name) {
            let _v = files.insert(name.clone(), bytes.clone());
        }
    }
    Ok((order, files))
}

fn validate_covering_name(
    name: &str,
    seen_lower: &mut BTreeSet<String>,
) -> Result<(), ReceiptError> {
    if name.contains('/') || name.contains('\\') || name.contains("..") || !name.ends_with(".v") {
        return Err(ReceiptError::invalid(format!(
            "invalid covering file name `{name}` in `files.txt`"
        )));
    }
    let lower = name.to_ascii_lowercase();
    if lower == "spec.v" || lower == "exec.v" {
        return Err(ReceiptError::invalid(format!(
            "covering file `{name}` cannot override `{name}`"
        )));
    }
    if !seen_lower.insert(lower) {
        return Err(ReceiptError::invalid(format!(
            "covering `files.txt` lists duplicate or case-colliding file `{name}`"
        )));
    }
    Ok(())
}

pub(super) fn read_v_map(dir: &Path) -> Result<BTreeMap<String, Vec<u8>>, ReceiptError> {
    let mut out = BTreeMap::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for path in files_below(dir)? {
        let rel = posix_relative(&path, dir);
        if rel.ends_with(".v") {
            let bytes = std::fs::read(&path).map_err(|error| ReceiptError::io(&path, &error))?;
            let _v = out.insert(rel, bytes);
        }
    }
    Ok(out)
}
