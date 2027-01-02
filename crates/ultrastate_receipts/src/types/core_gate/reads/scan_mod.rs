// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Collects `src/lib.rs` and transitively declared library modules, excluding `src/bin/`.

use std::collections::BTreeSet;
use std::path::Path;

/// Collects `src/lib.rs` and its transitively declared `mod <ident>;` library files, strictly
/// excluding `src/bin/`.
pub(super) fn collect_library_sources(
    crate_folder: &Path,
) -> Result<Vec<(String, String)>, String> {
    let mut queue = vec!["src/lib.rs".to_owned()];
    let mut seen = BTreeSet::new();
    let mut collected = Vec::new();
    while let Some(rel) = queue.pop() {
        if rel.starts_with("src/bin/") || !rel.starts_with("src/") {
            return Err(format!("library module path `{rel}` escapes library root"));
        }
        if !seen.insert(rel.clone()) {
            continue;
        }
        let abs = crate_folder.join(&rel);
        let text =
            std::fs::read_to_string(&abs).map_err(|err| format!("cannot read `{rel}`: {err}"))?;
        let dir = mod_child_dir(&rel);
        for name in scan_mod_declarations(&text) {
            let file_path = format!("{dir}/{name}.rs");
            let mod_path = format!("{dir}/{name}/mod.rs");
            let candidate = if crate_folder.join(&file_path).is_file() {
                file_path
            } else if crate_folder.join(&mod_path).is_file() {
                mod_path
            } else {
                return Err(format!("module `{name}` declared in `{rel}` has no file"));
            };
            if candidate.starts_with("src/bin/") {
                return Err(format!(
                    "library module `{rel}` must not include `{candidate}`"
                ));
            }
            if !seen.contains(&candidate) {
                queue.push(candidate);
            }
        }
        collected.push((rel, text));
    }
    collected.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(collected)
}

fn mod_child_dir(rel: &str) -> String {
    match rel.rsplit_once('/') {
        Some((folder, "lib.rs" | "mod.rs")) => folder.to_owned(),
        _ => rel.trim_end_matches(".rs").to_owned(),
    }
}

fn scan_mod_declarations(text: &str) -> Vec<String> {
    let code = strip_rust_comments_and_strings(text);
    let tokens: Vec<&str> = code
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != ';')
        .filter(|tok| !tok.is_empty())
        .collect();
    let mut mods = Vec::new();
    for pair in tokens.windows(2) {
        if pair[0] == "mod" {
            if let Some(name) = pair[1].strip_suffix(';') {
                if !name.is_empty() {
                    mods.push(name.to_owned());
                }
            }
        }
    }
    mods
}

fn strip_rust_comments_and_strings(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"//") {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else if bytes[i..].starts_with(b"/*") {
            i = skip_block_comment(bytes, i + 2);
            out.push(' ');
        } else if (bytes[i] == b'b' || bytes[i] == b'c') && bytes.get(i + 1) == Some(&b'"') {
            i = skip_basic_string(bytes, i + 2);
            out.push(' ');
        } else if bytes[i] == b'"' {
            i = skip_basic_string(bytes, i + 1);
            out.push(' ');
        } else if (bytes[i] == b'b' || bytes[i] == b'c')
            && bytes.get(i + 1) == Some(&b'r')
            && matches!(bytes.get(i + 2), Some(b'"' | b'#'))
        {
            if let Some(next) = skip_raw_string(bytes, i + 2) {
                i = next;
                out.push(' ');
            } else {
                out.push(bytes[i] as char);
                i += 1;
            }
        } else if bytes[i] == b'r' && matches!(bytes.get(i + 1), Some(b'"' | b'#')) {
            if let Some(next) = skip_raw_string(bytes, i + 1) {
                i = next;
                out.push(' ');
            } else {
                out.push('r');
                i += 1;
            }
        } else if bytes[i] == b'\'' {
            if let Some(next) = skip_char_literal(bytes, i + 1) {
                i = next;
                out.push(' ');
            } else {
                out.push('\'');
                i += 1;
            }
        } else {
            let ch = source[i..].chars().next().unwrap_or(' ');
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn skip_block_comment(bytes: &[u8], mut i: usize) -> usize {
    let mut depth = 1usize;
    while i < bytes.len() && depth > 0 {
        if bytes[i..].starts_with(b"/*") {
            depth += 1;
            i += 2;
        } else if bytes[i..].starts_with(b"*/") {
            depth -= 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    i
}

fn skip_basic_string(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
        } else if bytes[i] == b'"' {
            return i + 1;
        } else {
            i += 1;
        }
    }
    i
}

fn skip_raw_string(bytes: &[u8], mut i: usize) -> Option<usize> {
    let mut hashes = 0usize;
    while bytes.get(i) == Some(&b'#') {
        hashes += 1;
        i += 1;
    }
    if bytes.get(i) != Some(&b'"') {
        return None;
    }
    i += 1;
    while i < bytes.len() {
        if bytes[i] == b'"'
            && bytes[i + 1..].len() >= hashes
            && bytes[i + 1..i + 1 + hashes].iter().all(|&b| b == b'#')
        {
            return Some(i + 1 + hashes);
        }
        i += 1;
    }
    Some(bytes.len())
}

fn skip_char_literal(bytes: &[u8], i: usize) -> Option<usize> {
    if bytes.get(i) == Some(&b'\\') {
        let mut end = i + 2;
        while end < bytes.len() && end <= i + 10 {
            if bytes[end] == b'\'' {
                return Some(end + 1);
            }
            end += 1;
        }
        return None;
    }
    if bytes.get(i + 1) == Some(&b'\'') {
        return Some(i + 2);
    }
    None
}
