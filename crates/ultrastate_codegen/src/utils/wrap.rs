// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Wrapping of generated documentation.

/// `text` as `//! ` lines of at most 100 characters, broken greedily at spaces.
pub(crate) fn inner_doc(text: &str) -> String {
    let mut lines = Vec::new();
    let mut line = String::from("//!");
    for word in text.split(' ') {
        if line.len() > "//!".len() && line.len() + 1 + word.len() > 100 {
            lines.push(std::mem::replace(&mut line, String::from("//!")));
        }
        line.push(' ');
        line.push_str(word);
    }
    lines.push(line);
    lines.join("\n") + "\n"
}
