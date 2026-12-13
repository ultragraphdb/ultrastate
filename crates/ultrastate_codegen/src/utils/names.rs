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

/// `location` as a generated doc cites it: `SynodPriest.tla:38`.
pub(crate) fn cite(location: &Location) -> String {
    format!("{}.tla:{}", location.module(), location.line())
}

#[cfg(test)]
#[path = "../../tests/utils/names_tests.rs"]
mod names_tests;
