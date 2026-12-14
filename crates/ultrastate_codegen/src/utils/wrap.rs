// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Wrapping of generated documentation.

/// `text` as `//! ` lines of at most 100 characters, broken greedily at spaces.
pub(crate) fn inner_doc(text: &str) -> String {
    wrapped("//!", text)
}

/// `text` as `/// ` lines of at most 100 characters, the documentation of an item, broken
/// greedily at spaces.
pub(crate) fn item_doc(text: &str) -> String {
    wrapped("///", text)
}

/// `text` as `    /// ` lines of at most 100 characters, the documentation of an item in an
/// `impl` block, broken greedily at spaces.
pub(crate) fn method_doc(text: &str) -> String {
    wrapped("    ///", text)
}

/// `text` as lines that start with `prefix` and a space, of at most 100 characters, broken
/// greedily at spaces.
fn wrapped(prefix: &str, text: &str) -> String {
    let mut lines = Vec::new();
    let mut line = String::from(prefix);
    for word in text.split(' ') {
        if line.len() > prefix.len() && line.len() + 1 + word.len() > 100 {
            lines.push(std::mem::replace(&mut line, String::from(prefix)));
        }
        line.push(' ');
        line.push_str(word);
    }
    lines.push(line);
    lines.join("\n") + "\n"
}

#[cfg(test)]
#[path = "../../tests/utils/wrap_tests.rs"]
mod wrap_tests;
