// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Shaping of printed Rust: parentheses, identifiers and variant patterns.

use std::collections::BTreeSet;

use crate::utils::names::{is_keyword, snake, variant_name};

/// The variant tagged `tag` of the union `U` as the generated crate writes it, in an expression
/// or a pattern: `U(UCase::T)` without fields, `U(UCase::T { inner })` otherwise. Only the
/// generated crate reaches the field of `U`.
pub(crate) fn variant(union: &str, tag: &str, inner: &str) -> String {
    format!("{union}({})", case_variant(union, tag, inner))
}

/// The variant tagged `tag` of the enum of the union `U`'s variants: `UCase::T` without fields,
/// `UCase::T { inner }` otherwise.
pub(crate) fn case_variant(union: &str, tag: &str, inner: &str) -> String {
    let (case, name) = (case_name(union), variant_name(tag));
    if inner.trim().is_empty() {
        format!("{case}::{name}")
    } else {
        format!("{case}::{name} {{ {inner} }}")
    }
}

/// The enum of the union `union`'s variants: `MessageCase` for `Message`.
pub(crate) fn case_name(union: &str) -> String {
    format!("{union}Case")
}

/// The checked constructor of the variant tagged `tag`: its variant name in snake case, with
/// `_value` appended while it is a keyword or another method of the union.
pub(crate) fn constructor_name(tag: &str) -> String {
    let mut name = snake(&variant_name(tag));
    while is_keyword(&name) || ["case", "index", "from_index"].contains(&name.as_str()) {
        name.push_str("_value");
    }
    name
}

/// `stem`, with `_value` appended while `taken` holds it; `taken` holds the name from then on.
pub(crate) fn free_name(stem: &str, taken: &mut BTreeSet<String>) -> String {
    let mut name = stem.to_owned();
    while !taken.insert(name.clone()) {
        name.push_str("_value");
    }
    name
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

/// Whether `code` uses the variable or item `name`: as a whole identifier, not as a field after
/// `.`, a path segment after `::`, as in `Message::Set`, or a field label before a single `:`,
/// as in `Node { at: 1 }`.
pub(crate) fn uses(code: &str, name: &str) -> bool {
    !use_ends(code, name).is_empty()
}

/// How many uses of `name` `code` holds, as [`uses`] counts them.
pub(crate) fn use_count(code: &str, name: &str) -> usize {
    use_ends(code, name).len()
}

/// Whether `code` calls the function `name`: a use of `name` followed by `(`. A local of that
/// name, as the `r` of `let r = i - 7`, is no call.
pub(crate) fn calls(code: &str, name: &str) -> bool {
    use_ends(code, name)
        .into_iter()
        .any(|end| code.get(end..).is_some_and(|rest| rest.starts_with('(')))
}

/// Whether `code` calls the function `name` or maps with it, as `.map(name)`. A method of that
/// name declared, as `fn name(&self)`, is no call.
pub(crate) fn calls_or_maps(code: &str, name: &str) -> bool {
    use_ends(code, name).into_iter().any(|end| {
        let declared = code
            .get(..end - name.len())
            .is_some_and(|before| before.ends_with("fn "));
        let called = !declared && code.get(end..).is_some_and(|rest| rest.starts_with('('));
        let mapped = code.get(end..).is_some_and(|rest| rest.starts_with(')'))
            && code
                .get(..end - name.len())
                .is_some_and(|before| before.ends_with(".map("));
        called || mapped
    })
}

/// `code`, which holds no comment, with every string literal empty: its words name no item.
pub(crate) fn without_literals(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let (mut inside, mut escaped) = (false, false);
    for c in code.chars() {
        if inside && escaped {
            escaped = false;
        } else if inside && c == '\\' {
            escaped = true;
        } else if c == '"' {
            inside = !inside;
            out.push(c);
        } else if !inside {
            out.push(c);
        }
    }
    out
}

/// `code` with each use of `name`, as [`uses`] counts them, replaced by `to`.
pub(crate) fn rename(code: &str, name: &str, to: &str) -> String {
    let mut out = String::new();
    let mut last = 0;
    for end in use_ends(code, name) {
        let start = end - name.len();
        out.push_str(code.get(last..start).unwrap_or_default());
        out.push_str(to);
        last = end;
    }
    out.push_str(code.get(last..).unwrap_or_default());
    out
}

/// The byte offset past each use of `name` in `code`, as [`uses`] counts them.
fn use_ends(code: &str, name: &str) -> Vec<usize> {
    let mut ends = Vec::new();
    if name.is_empty() {
        return ends;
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
            .is_none_or(|b| !ident(*b) && *b != b'.' && *b != b':');
        let label = bytes.get(end) == Some(&b':') && bytes.get(end + 1) != Some(&b':');
        let after = bytes.get(end).is_none_or(|b| !ident(*b)) && !label;
        if before && after {
            ends.push(end);
        }
        from = end;
    }
    ends
}

/// `code` without parentheses that enclose all of it.
pub(crate) fn bare(code: &str) -> String {
    strip(code, '(', ')')
}

/// `code` without braces that enclose all of it: the statements and value of a block that is
/// a function's whole body.
pub(crate) fn unblock(code: &str) -> String {
    strip(code, '{', '}')
}

/// The branch `code` of an `if` without the braces around the locals it opens with, which the
/// branch's own braces scope. The block of an `EXCEPT`, which opens with a mutable copy, keeps
/// its braces.
pub(crate) fn branch_body(code: &str) -> String {
    let s = bare(code);
    if s.starts_with("{ let ") && !s.starts_with("{ let mut ") {
        unblock(&s)
    } else {
        s
    }
}

/// The field `name` of a struct literal or pattern given `code`: the field's name alone when
/// `code` is a local of that name.
pub(crate) fn field(name: &str, code: &str) -> String {
    if name == code {
        name.to_owned()
    } else {
        format!("{name}: {code}")
    }
}

/// `code` without pairs of `open` and `close` that enclose all of it.
fn strip(code: &str, open: char, close: char) -> String {
    let mut s = code.trim();
    while let Some(inner) = s
        .strip_prefix(open)
        .and_then(|rest| rest.strip_suffix(close))
    {
        if !encloses_all(s, open, close) {
            break;
        }
        s = inner.trim();
    }
    s.to_owned()
}

/// Whether the `open` that opens `s` closes at its last character.
fn encloses_all(s: &str, open: char, close: char) -> bool {
    let mut depth = 0_i32;
    let last = s.len().saturating_sub(1);
    for (i, c) in s.char_indices() {
        if c == open {
            depth += 1;
        } else if c == close {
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
