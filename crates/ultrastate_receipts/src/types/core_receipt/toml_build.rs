// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Minimal TOML scanner detecting `build = ...` in a crate's `Cargo.toml`.

/// Whether `text` defines `build = ...` in `[package]`, as a dotted `package.build` key, or
/// inside a `package = { ... }` inline table (handling quoted keys/tables and skipping `#`
/// comments and multiline strings).
pub(super) fn has_manifest_build_key(text: &str) -> bool {
    let mut section = String::new();
    let mut multiline: Option<u8> = None;
    for raw in text.lines() {
        let stripped = strip_toml_line(raw, &mut multiline);
        let line = stripped.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(header) = parse_table_header(line) {
            section = header;
            continue;
        }
        let Some((raw_key, raw_val)) = split_toml_kv(line) else {
            continue;
        };
        let key = split_key_path(raw_key);
        if (section == "package" && key == ["build"])
            || (section.is_empty() && key == ["package", "build"])
            || (section.is_empty() && key == ["package"] && inline_table_has_build(raw_val))
        {
            return true;
        }
    }
    false
}

/// Strips multiline string bodies and trailing `#` comments outside quotes from one TOML line.
pub(crate) fn strip_toml_line(raw: &str, multiline: &mut Option<u8>) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        if let Some(delim) = *multiline {
            if bytes[i..].starts_with(&[delim, delim, delim]) {
                *multiline = None;
                i += 3;
            } else if delim == b'"' && bytes[i] == b'\\' {
                i = (i + 2).min(bytes.len());
            } else {
                i += 1;
            }
            continue;
        }
        let b = bytes[i];
        if let Some(q) = quote {
            out.push(b);
            if q == b'"' && b == b'\\' && i + 1 < bytes.len() {
                out.push(bytes[i + 1]);
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
            i += 1;
        } else if bytes[i..].starts_with(b"\"\"\"") {
            *multiline = Some(b'"');
            i += 3;
        } else if bytes[i..].starts_with(b"'''") {
            *multiline = Some(b'\'');
            i += 3;
        } else if b == b'#' {
            break;
        } else {
            if b == b'"' || b == b'\'' {
                quote = Some(b);
            }
            out.push(b);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Extracts a normalized `[section]` name (unquoting `"package"` / `'package'`).
pub(crate) fn parse_table_header(line: &str) -> Option<String> {
    if line.starts_with("[[") && line.ends_with("]]") {
        let inner = &line[2..line.len() - 2];
        return Some(format!("[{}]", split_key_path(inner).join(".")));
    }
    let inner = line.strip_prefix('[')?.strip_suffix(']')?;
    Some(split_key_path(inner).join("."))
}

/// Splits a TOML `key = value` line at the first `=` outside quotes.
pub(crate) fn split_toml_kv(line: &str) -> Option<(&str, &str)> {
    let bytes = line.as_bytes();
    let mut quote: Option<u8> = None;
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
        } else if b == b'"' || b == b'\'' {
            quote = Some(b);
        } else if b == b'=' {
            return Some((line[..i].trim(), line[i + 1..].trim()));
        }
        i += 1;
    }
    None
}

/// Splits a dotted TOML key path and unquotes basic or literal key segments.
pub(crate) fn split_key_path(key: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<u8> = None;
    let bytes = key.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if q == b'"' && b == b'\\' && i + 1 < bytes.len() {
                cur.push(bytes[i + 1] as char);
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            } else {
                cur.push(b as char);
            }
        } else if b == b'"' || b == b'\'' {
            quote = Some(b);
        } else if b == b'.' {
            parts.push(cur.trim().to_owned());
            cur.clear();
        } else {
            cur.push(b as char);
        }
        i += 1;
    }
    if !cur.trim().is_empty() {
        parts.push(cur.trim().to_owned());
    }
    parts
}

/// Whether an inline table value `{ ... }` defines a top-level `build` key.
fn inline_table_has_build(value: &str) -> bool {
    let Some(inner) = value.strip_prefix('{').and_then(|s| s.strip_suffix('}')) else {
        return false;
    };
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let mut start = 0usize;
    let bytes = inner.as_bytes();
    let mut i = 0;
    while i <= bytes.len() {
        let at_end = i == bytes.len();
        let b = if at_end { b',' } else { bytes[i] };
        if !at_end {
            if let Some(q) = quote {
                if q == b'"' && b == b'\\' {
                    i += 2;
                    continue;
                }
                if b == q {
                    quote = None;
                }
                i += 1;
                continue;
            }
            match b {
                b'"' | b'\'' => quote = Some(b),
                b'{' | b'[' => depth += 1,
                b'}' | b']' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        if (at_end || (b == b',' && depth == 0)) && i >= start {
            if let Some((k, _)) = split_toml_kv(inner[start..i].trim()) {
                if split_key_path(k) == ["build"] {
                    return true;
                }
            }
            start = i + 1;
        }
        i += 1;
    }
    false
}
