// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Low-level TOML line joining and value parsing helpers for `manifest`.

use std::path::Path;

use crate::types::core_receipt::{
    parse_table_header, split_key_path, split_toml_kv, strip_toml_line,
};
use crate::utils::text_files::read_text;

pub(super) fn is_forbidden_dep_table(base: &str) -> bool {
    base == "dev-dependencies"
        || base.starts_with("dev-dependencies.")
        || base == "build-dependencies"
        || base.starts_with("build-dependencies.")
        || base == "patch"
        || base.starts_with("patch.")
        || base == "replace"
        || base == "target"
        || base.starts_with("target.")
}

pub(super) fn resolve_edition(
    edition: Option<&str>,
    edition_workspace: bool,
    root: &Path,
    crate_name: &str,
    problems: &mut Vec<String>,
) -> String {
    let raw = if let Some(ed) = edition {
        ed.to_owned()
    } else if edition_workspace {
        match read_workspace_edition(root) {
            Some(ed) => ed,
            None => {
                problems.push(format!(
                    "Core `{crate_name}` uses `edition.workspace = true`, but root Cargo.toml has no `[workspace.package].edition`"
                ));
                return "2021".to_owned();
            }
        }
    } else {
        "2015".to_owned()
    };
    if matches!(raw.as_str(), "2015" | "2018" | "2021" | "2024") {
        raw
    } else {
        problems.push(format!("unsupported Rust edition `{raw}`"));
        "2021".to_owned()
    }
}

pub(super) fn read_workspace_edition(root: &Path) -> Option<String> {
    let text = read_text(&root.join("Cargo.toml")).ok()?;
    let mut section = String::new();
    for line in logical_toml_lines(&text) {
        if let Some(header) = parse_table_header(&line) {
            section = header;
            continue;
        }
        if section == "workspace.package" {
            if let Some((k, v)) = split_toml_kv(&line) {
                if split_key_path(k) == ["edition"] {
                    return unquote_string(v);
                }
            }
        }
    }
    None
}

/// Strips comments/multiline strings and joins lines whose `[` / `{` delimiters stay open.
pub(super) fn logical_toml_lines(text: &str) -> Vec<String> {
    let mut multiline = None;
    let mut out = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    for raw in text.lines() {
        let stripped = strip_toml_line(raw, &mut multiline);
        let trimmed = stripped.trim();
        if trimmed.is_empty() && depth == 0 {
            continue;
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(trimmed);
        depth = bracket_depth(&current);
        if depth == 0 && !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn bracket_depth(line: &str) -> usize {
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if q == b'"' && b == b'\\' {
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
        } else {
            match b {
                b'"' | b'\'' => quote = Some(b),
                b'{' | b'[' => depth += 1,
                b'}' | b']' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        i += 1;
    }
    depth
}

pub(super) fn parse_inline_table(value: &str) -> Vec<(String, String)> {
    let Some(inner) = value.strip_prefix('{').and_then(|s| s.strip_suffix('}')) else {
        return Vec::new();
    };
    split_top_level(inner)
        .into_iter()
        .filter_map(|part| split_toml_kv(part).map(|(k, v)| (k.to_owned(), v.to_owned())))
        .collect()
}

pub(super) fn inline_has_workspace_true(val: &str) -> bool {
    parse_inline_table(val)
        .into_iter()
        .any(|(k, v)| split_key_path(&k) == ["workspace"] && v.trim() == "true")
}

pub(super) fn parse_string_array(val: &str) -> Vec<String> {
    let Some(inner) = val.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
        return Vec::new();
    };
    split_top_level(inner)
        .into_iter()
        .filter_map(unquote_string)
        .collect()
}

fn split_top_level(inner: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let mut start = 0usize;
    let bytes = inner.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if q == b'"' && b == b'\\' {
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
        } else {
            match b {
                b'"' | b'\'' => quote = Some(b),
                b'{' | b'[' => depth += 1,
                b'}' | b']' => depth = depth.saturating_sub(1),
                b',' if depth == 0 => {
                    let piece = inner[start..i].trim();
                    if !piece.is_empty() {
                        parts.push(piece);
                    }
                    start = i + 1;
                }
                _ => {}
            }
        }
        i += 1;
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts
}

pub(super) fn unquote_string(val: &str) -> Option<String> {
    let trimmed = val.trim();
    let inner = trimmed
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| {
            trimmed
                .strip_prefix('\'')
                .and_then(|s| s.strip_suffix('\''))
        })?;
    Some(inner.to_owned())
}
