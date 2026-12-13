// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Scanning of TLA+ source text past white space and comments.

/// The offset of the first byte at or after `at` in `source` that is neither white space, nor
/// part of a comment (`\* ...` to the end of the line, or `(* ... *)`, which nests), nor one of
/// `extra`.
pub(crate) fn skip_trivia(source: &str, at: usize, extra: &[u8]) -> usize {
    let bytes = source.as_bytes();
    let mut i = at;
    loop {
        match (bytes.get(i), bytes.get(i + 1)) {
            (Some(b'\\'), Some(b'*')) => {
                i = source
                    .get(i..)
                    .and_then(|rest| rest.find('\n'))
                    .map_or(bytes.len(), |n| i + n + 1);
            }
            (Some(b'('), Some(b'*')) => i = block_end(bytes, i),
            (Some(c), _) if c.is_ascii_whitespace() || extra.contains(c) => i += 1,
            _ => return i,
        }
    }
}

/// The offset after the `*)` that closes the comment `(*` at `at` opens.
fn block_end(bytes: &[u8], at: usize) -> usize {
    let mut depth = 0_usize;
    let mut i = at;
    while let (Some(a), Some(b)) = (bytes.get(i), bytes.get(i + 1)) {
        if (*a, *b) == (b'(', b'*') {
            depth += 1;
            i += 2;
        } else if (*a, *b) == (b'*', b')') {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return i;
            }
        } else {
            i += 1;
        }
    }
    bytes.len()
}

/// Whether the keyword `word` stands at `at` in `source`: not the start of a longer name.
pub(crate) fn keyword_at(source: &str, at: usize, word: &str) -> bool {
    let rest = source.get(at..).unwrap_or_default();
    rest.starts_with(word)
        && rest
            .as_bytes()
            .get(word.len())
            .is_none_or(|b| !b.is_ascii_alphanumeric() && *b != b'_')
}

#[cfg(test)]
#[path = "../../tests/utils/trivia_tests.rs"]
mod trivia_tests;
