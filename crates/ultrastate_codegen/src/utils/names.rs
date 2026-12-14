// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Rust names from TLA+ names, and citations of the specification.

use ultrastate_tla::Location;

/// `lastTried` as `last_tried`.
pub(crate) fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// `NoBallot` as `NO_BALLOT`.
pub(crate) fn upper(name: &str) -> String {
    snake(name).to_uppercase()
}

/// `idle` as `Idle`: the first character in upper case.
pub(crate) fn pascal(name: &str) -> String {
    let mut chars = name.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// `last_vote` as `LastVote`.
pub(crate) fn pascal_of(snake_name: &str) -> String {
    snake_name.split('_').map(pascal).collect()
}

/// The Rust variant a TLA+ string names: its runs of ASCII letters and digits, each with its
/// first character in upper case, joined. `"view-change"` and `"viewChange"` are `ViewChange`,
/// `"NextBallot"` stays `NextBallot`.
pub(crate) fn variant_name(text: &str) -> String {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .map(pascal)
        .collect()
}

/// Whether `name`, a [`variant_name`], is a Rust identifier: it starts with a letter and is no
/// keyword.
pub(crate) fn is_variant_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic()) && !is_keyword(name)
}

/// The keywords of Rust 2024, strict and reserved: no local takes one as its name.
const KEYWORDS: [&str; 52] = [
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "try", "type",
    "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Whether `name` is a keyword of Rust.
pub(crate) fn is_keyword(name: &str) -> bool {
    KEYWORDS.contains(&name)
}

/// `location` as a generated doc cites it: `SynodPriest.tla:38`.
pub(crate) fn cite(location: &Location) -> String {
    format!("{}.tla:{}", location.module(), location.line())
}

#[cfg(test)]
#[path = "../../tests/utils/names_tests.rs"]
mod names_tests;
