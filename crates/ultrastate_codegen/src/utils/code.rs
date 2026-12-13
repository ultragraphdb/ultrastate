// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Shaping of printed Rust: parentheses, identifiers and variant patterns.

/// `U::T` for a variant without fields, `U::T { inner }` otherwise.
pub(crate) fn variant(union: &str, tag: &str, inner: &str) -> String {
    if inner.trim().is_empty() {
        format!("{union}::{tag}")
    } else {
        format!("{union}::{tag} {{ {inner} }}")
    }
}

/// Whether `code` is an identifier or an integer literal: an argument that needs no `let`.
pub(crate) fn is_simple(code: &str) -> bool {
    let c = bare(code);
    let ident = !c.is_empty()
        && !c.starts_with(|ch: char| ch.is_ascii_digit())
        && c.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
    let digits = c.strip_prefix('-').unwrap_or(&c);
    let number = !digits.is_empty() && digits.chars().all(|ch| ch.is_ascii_digit());
    ident || number
}

/// Whether `code` holds integer literals and operators alone, which Rust gives no type until
/// the context does: `7`, `(-7)`, `(7 + 1)`.
pub(crate) fn is_untyped(code: &str) -> bool {
    let c = bare(code);
    c.chars().any(|ch| ch.is_ascii_digit())
        && c.chars()
            .all(|ch| ch.is_ascii_digit() || matches!(ch, ' ' | '(' | ')' | '+' | '-' | '*'))
}

/// Whether `code` uses the variable `name`: as a whole identifier, not as a field after `.`.
pub(crate) fn uses(code: &str, name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let bytes = code.as_bytes();
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut from = 0;
    while let Some(at) = code.get(from..).and_then(|rest| rest.find(name)) {
        let start = from + at;
        let end = start + name.len();
        let before = start
            .checked_sub(1)
            .and_then(|i| bytes.get(i))
            .is_none_or(|b| !ident(*b) && *b != b'.');
        let after = bytes.get(end).is_none_or(|b| !ident(*b));
        if before && after {
            return true;
        }
        from = end;
    }
    false
}

/// `code` without parentheses that enclose all of it.
pub(crate) fn bare(code: &str) -> String {
    let mut s = code.trim();
    while let Some(inner) = s.strip_prefix('(').and_then(|rest| rest.strip_suffix(')')) {
        if !encloses_all(s) {
            break;
        }
        s = inner.trim();
    }
    s.to_owned()
}

/// Whether the parenthesis that opens `s` closes at its last character.
fn encloses_all(s: &str) -> bool {
    let mut depth = 0_i32;
    let last = s.len().saturating_sub(1);
    for (i, c) in s.char_indices() {
        if c == '(' {
            depth += 1;
        } else if c == ')' {
            depth -= 1;
            if depth == 0 && i != last {
                return false;
            }
        }
    }
    true
}

/// Whether `code` needs no parentheses as an operand: no space outside brackets, no prefix, and
/// not a block, which Rust reads as a statement of its own at the start of one.
pub(crate) fn atomic(code: &str) -> bool {
    let s = bare(code);
    if s.starts_with(['-', '!', '&', '{']) {
        return false;
    }
    let mut depth = 0_i32;
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ' ' if depth == 0 => return false,
            _ => {}
        }
    }
    true
}

/// `code` as an operand: in parentheses unless it is atomic.
pub(crate) fn paren(code: &str) -> String {
    let s = bare(code);
    if atomic(&s) { s } else { format!("({s})") }
}

#[cfg(test)]
#[path = "../../tests/utils/code_tests.rs"]
mod code_tests;
