// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::Printer;
use crate::utils::code::uses;
use crate::utils::helpers::helpers;

impl Printer<'_> {
    /// The helpers the printed functions and `extra` call, and the helpers those call, in the
    /// helpers' order. `set_bits` is the width of `Set`. Comments call nothing.
    #[must_use]
    pub fn helpers(&self, extra: &str, set_bits: u32) -> Vec<(String, String)> {
        let mut text: String = self.functions().iter().map(|f| f.code()).collect();
        text.push_str(extra);
        let code = without_comments(&text);
        let all = helpers(set_bits);
        let mut wanted: Vec<&str> = all
            .iter()
            .filter(|(n, _)| uses(&code, n))
            .map(|(n, _)| *n)
            .collect();
        let callers: String = all
            .iter()
            .filter(|(n, _)| wanted.contains(n))
            .map(|(_, c)| without_comments(c))
            .collect();
        wanted.extend(
            all.iter()
                .filter(|(n, _)| uses(&callers, n))
                .map(|(n, _)| *n),
        );
        all.iter()
            .filter(|(n, _)| wanted.contains(n))
            .map(|(n, c)| ((*n).to_owned(), c.clone()))
            .collect()
    }
}

/// `code` without its comment lines.
fn without_comments(code: &str) -> String {
    code.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}
