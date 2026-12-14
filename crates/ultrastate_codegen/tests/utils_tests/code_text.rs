// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Checks of generated code that ignore its layout. rustfmt wraps and indents a snippet by the
//! code around it, so a check compares the code and the snippet squeezed: without whitespace,
//! but for one space between two words, which rustfmt never joins or splits.

/// `text` without whitespace, but for one space where whitespace separates two characters of
/// words: of identifiers, keywords or numbers.
pub fn squeezed(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut gap = false;
    for c in text.chars() {
        if c.is_whitespace() {
            gap = true;
            continue;
        }
        if gap && word(c) && out.chars().next_back().is_some_and(word) {
            out.push(' ');
        }
        gap = false;
        out.push(c);
    }
    out
}

/// Whether `c` is a character of a word.
fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Where `snippet` first occurs in `code`, both squeezed, as an offset into the squeezed code.
/// A snippet that begins or ends with a character of a word occurs only where that word begins
/// or ends: `event::check` does not occur in `local_event::check`.
pub fn code_find(code: &str, snippet: &str) -> Option<usize> {
    let (code, snippet) = (squeezed(code), squeezed(snippet));
    code.match_indices(&snippet).map(|(at, _)| at).find(|&at| {
        let before = code[..at].chars().next_back();
        let after = code[at + snippet.len()..].chars().next();
        !(snippet.starts_with(word) && before.is_some_and(word))
            && !(snippet.ends_with(word) && after.is_some_and(word))
    })
}

/// `code` holds `snippet`, both squeezed, as `code_find` finds it; or the test fails naming both.
pub fn assert_code_contains(code: &str, snippet: &str) {
    assert!(
        code_find(code, snippet).is_some(),
        "the code lacks, whitespace aside, the snippet\n{snippet}\n--- in the code\n{code}"
    );
}

/// `code` lacks `snippet`, both squeezed, even within a longer word; or the test fails naming
/// both.
pub fn assert_code_lacks(code: &str, snippet: &str) {
    assert!(
        !squeezed(code).contains(&squeezed(snippet)),
        "the code holds, whitespace aside, the snippet\n{snippet}\n--- in the code\n{code}"
    );
}
