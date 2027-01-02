// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Low-level Gallina lemma and range-bound extraction helpers for `plan`.

use super::contract::FieldBounds;

/// One `Lemma <name> : <statement>.` extracted from a generated lemma `.v` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ExtractedLemma {
    name: String,
    statement: String,
}

impl ExtractedLemma {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn statement(&self) -> &str {
        &self.statement
    }
}

/// Extracts every `Lemma <name> : <statement>.` from `source` after stripping `(* ... *)` comments.
pub(crate) fn extract_lemmas(source: &str) -> Result<Vec<ExtractedLemma>, String> {
    let stripped = strip_rocq_comments(source);
    let mut lemmas = Vec::new();
    let mut rest = stripped.as_str();
    while let Some(pos) = find_lemma_keyword(rest) {
        let after = &rest[pos + "Lemma".len()..];
        let after_ws = after.trim_start();
        let name: String = after_ws
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '\'')
            .collect();
        let after_name = after_ws[name.len()..].trim_start();
        let Some(after_colon) = after_name.strip_prefix(':') else {
            return Err(format!("Lemma `{name}` is missing `:`"));
        };
        let Some(end) = find_statement_end(after_colon) else {
            return Err(format!("Lemma `{name}` statement has no terminating `.`"));
        };
        let statement = after_colon[..end].trim().to_owned();
        if name.is_empty() || statement.is_empty() {
            return Err("empty Lemma name or statement".to_owned());
        }
        lemmas.push(ExtractedLemma { name, statement });
        rest = &after_colon[end + 1..];
    }
    Ok(lemmas)
}

fn find_lemma_keyword(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(offset) = text[i..].find("Lemma") {
        let at = i + offset;
        let prev_ok = at == 0 || {
            let prev = bytes[at - 1];
            !prev.is_ascii_alphanumeric() && prev != b'_' && prev != b'\''
        };
        let after = at + "Lemma".len();
        let next_ok = bytes.get(after).is_some_and(u8::is_ascii_whitespace);
        if prev_ok && next_ok {
            return Some(at);
        }
        i = after;
    }
    None
}

fn find_statement_end(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'.' && bytes.get(i + 1).is_none_or(u8::is_ascii_whitespace) {
            return Some(i);
        }
    }
    None
}

fn strip_rocq_comments(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut out = String::with_capacity(source.len());
    let mut depth = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"(*") {
            depth += 1;
            i += 2;
        } else if depth > 0 && bytes[i..].starts_with(b"*)") {
            depth -= 1;
            i += 2;
        } else if depth > 0 {
            if bytes[i] == b'\n' {
                out.push('\n');
            }
            i += 1;
        } else {
            let ch = source[i..].chars().next().unwrap_or(' ');
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

/// Whether `text` contains `needle` with identifier boundaries on both sides.
pub(super) fn contains_ident_phrase(text: &str, needle: &str) -> bool {
    let bytes = text.as_bytes();
    let mut offset = 0;
    while let Some(pos) = text[offset..].find(needle) {
        let start = offset + pos;
        let end = start + needle.len();
        let prev_ok = start == 0 || !is_ident_byte(bytes[start - 1]);
        let next_ok = end == bytes.len() || !is_ident_byte(bytes[end]);
        if prev_ok && next_ok {
            return true;
        }
        offset = start + 1;
    }
    false
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'\''
}

pub(super) fn extract_field_range1(text: &str, field: &str) -> Option<FieldBounds> {
    let mut scan = text;
    while let Some(pos) = scan.find("forall ") {
        let after = &scan[pos..];
        let seg_end = after.find("/\\").unwrap_or(after.len());
        let seg = &after[..seg_end];
        if contains_ident_phrase(seg, field) {
            if let Some((lhs, rhs)) = seg.split_once("->") {
                if let Some((lo, hi)) = parse_bound(lhs).or_else(|| parse_bound(rhs)) {
                    return Some(FieldBounds::Range1 { lo, hi });
                }
            }
        }
        scan = &after["forall ".len()..];
    }
    None
}

pub(super) fn extract_field_range2(text: &str, field: &str) -> Option<FieldBounds> {
    let mut scan = text;
    while let Some(pos) = scan.find("forall ") {
        let after = &scan[pos..];
        let seg_end = after.find("/\\").unwrap_or(after.len());
        let seg = &after[..seg_end];
        if contains_ident_phrase(seg, field) {
            let parts: Vec<&str> = seg.split("->").collect();
            if let (Some(p0), Some(p1)) = (parts.first(), parts.get(1)) {
                if let Some((outer_lo, outer_hi)) = parse_bound(p0) {
                    let inner =
                        parse_bound(p1).or_else(|| parts.get(2).and_then(|p| parse_bound(p)));
                    if let Some((inner_lo, inner_hi)) = inner {
                        return Some(FieldBounds::Range2 {
                            outer_lo,
                            outer_hi,
                            inner_lo,
                            inner_hi,
                        });
                    }
                }
            }
        }
        scan = &after["forall ".len()..];
    }
    None
}

fn parse_bound(clause: &str) -> Option<(String, String)> {
    parse_le_range(clause).or_else(|| {
        clause
            .contains("Member ")
            .then(|| parse_member_bound(clause))
            .flatten()
            .map(|n| ("0".to_owned(), format!("({n} - 1)")))
    })
}

fn parse_le_range(clause: &str) -> Option<(String, String)> {
    let after_comma = clause.split_once(',').map_or(clause, |(_, r)| r);
    let body = after_comma.split_once("->").map_or(after_comma, |(l, _)| l);
    let (lo, rest) = body.split_once(" <= ")?;
    let (_, hi) = rest.split_once(" <= ")?;
    let lo = strip_unmatched_parens(lo.trim());
    let hi = strip_unmatched_parens(hi.trim());
    if lo.is_empty() || hi.is_empty() {
        return None;
    }
    Some((lo.to_owned(), hi.to_owned()))
}

fn strip_unmatched_parens(s: &str) -> &str {
    let mut cur = s.trim();
    loop {
        let opens = cur.bytes().filter(|&b| b == b'(').count();
        let closes = cur.bytes().filter(|&b| b == b')').count();
        if opens > closes && cur.starts_with('(') {
            cur = cur[1..].trim();
        } else if closes > opens && cur.ends_with(')') {
            cur = cur[..cur.len() - 1].trim();
        } else {
            return cur;
        }
    }
}

fn parse_member_bound(clause: &str) -> Option<String> {
    let after = clause.split_once("Member ")?.1;
    let bound: String = after
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    (!bound.is_empty()).then_some(bound)
}
