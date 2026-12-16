// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::Printer;
use crate::utils::code::{calls_or_maps, without_literals};
use crate::utils::helpers::helpers;

impl Printer<'_> {
    /// The helpers the printed functions and `extra` call, and the helpers those call, in the
    /// helpers' order. `set_bits` is the width of `Set`. Comments and string literals call
    /// nothing, nor does a method or a local of a helper's name.
    #[must_use]
    pub fn helpers(&self, extra: &str, set_bits: u32) -> Vec<(String, String)> {
        let mut text: String = self.functions().iter().map(|f| f.code()).collect();
        text.push_str(extra);
        let code = without_text(&text);
        let all = helpers(set_bits);
        let mut wanted: Vec<&str> = all
            .iter()
            .filter(|(n, _)| calls_or_maps(&code, n))
            .map(|(n, _)| *n)
            .collect();
        let callers: String = all
            .iter()
            .filter(|(n, _)| wanted.contains(n))
            .map(|(_, c)| without_text(c))
            .collect();
        wanted.extend(
            all.iter()
                .filter(|(n, _)| calls_or_maps(&callers, n))
                .map(|(n, _)| *n),
        );
        all.iter()
            .filter(|(n, _)| wanted.contains(n))
            .map(|(n, c)| ((*n).to_owned(), c.clone()))
            .collect()
    }
}

/// `code` without its comment lines and the text of its string literals.
fn without_text(code: &str) -> String {
    let lines: Vec<&str> = code
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    without_literals(&lines.join("\n"))
}
