// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

use crate::PanicCheck;

impl PanicCheck {
    /// The panic helpers the object file `bytes` names, demangled where the name is a legacy
    /// Rust symbol: each identifier in the object that mentions `panicking`,
    /// `panic_bounds_check` or `_fail`. None for an object without a path to a panic.
    #[must_use]
    pub fn scan(bytes: &[u8]) -> Vec<String> {
        let mut found = BTreeSet::new();
        let symbol = |b: &u8| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'$' | b'.' | b':');
        for word in bytes.split(|b| !symbol(b)) {
            let Ok(word) = std::str::from_utf8(word) else {
                continue;
            };
            if ["panicking", "panic_bounds_check", "_fail"]
                .iter()
                .any(|p| word.contains(p))
            {
                let _new = found.insert(demangle(word));
            }
        }
        found.into_iter().collect()
    }
}

/// The path of the legacy Rust symbol `word` (`_ZN4core9panicking5panic17h…E` is
/// `core::panicking::panic`), without its hash; `word` itself when it does not parse as one.
fn demangle(word: &str) -> String {
    let Some(start) = word.find("_ZN") else {
        return word.to_owned();
    };
    let mut rest = word.get(start + 3..).unwrap_or_default();
    let mut parts = Vec::new();
    while let Some(digits) = rest.find(|c: char| !c.is_ascii_digit()).filter(|n| *n > 0) {
        let Some(len) = rest.get(..digits).and_then(|d| d.parse::<usize>().ok()) else {
            break;
        };
        let Some(part) = rest.get(digits..digits + len) else {
            break;
        };
        parts.push(part);
        rest = rest.get(digits + len..).unwrap_or_default();
    }
    if !rest.is_empty() && !rest.starts_with('E') {
        return word.to_owned();
    }
    let is_hash = |p: &&str| p.len() == 17 && p.starts_with('h');
    if parts.last().is_some_and(is_hash) {
        let _hash = parts.pop();
    }
    if parts.is_empty() {
        word.to_owned()
    } else {
        parts.join("::")
    }
}
