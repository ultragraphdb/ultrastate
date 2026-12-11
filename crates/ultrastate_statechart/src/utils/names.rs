// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Names compared in a `const` context.

/// Whether two names are one.
pub(crate) const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether `trigger` is one of `triggers`.
pub(crate) const fn has(triggers: &[&str], trigger: &str) -> bool {
    let mut i = 0;
    while i < triggers.len() {
        if same(triggers[i], trigger) {
            return true;
        }
        i += 1;
    }
    false
}
