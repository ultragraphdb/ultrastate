// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Binding of repeated calls in a function body.

use crate::utils::code::{bare, uses};

/// Binds once each call that `code` makes more than once on the function's own parameters:
/// operators are pure and total, so evaluating one call early cannot change the result.
pub(crate) fn hoist(code: &str, params: &[String], fns: &[String]) -> String {
    let mut lets = String::new();
    let mut code = code.to_owned();
    for f in fns {
        let first = params.first().cloned().unwrap_or_default();
        for call in [
            format!("{f}({})", params.join(", ")),
            format!("{f}({first})"),
        ] {
            let local = format!("{f}_value");
            if calls(&code, &call).len() >= 2 && !uses(&code, &local) {
                code = replace_calls(&code, &call, &local);
                lets.push_str(&format!("let {local} = {call}; "));
                break;
            }
        }
    }
    if lets.is_empty() {
        code
    } else {
        format!("{lets}{}", bare(&code))
    }
}

/// The byte offsets of the occurrences of `call` in `code` that are calls of their own: not
/// the tail of a longer name, nor a method after `.`.
fn calls(code: &str, call: &str) -> Vec<usize> {
    let bytes = code.as_bytes();
    code.match_indices(call)
        .map(|(i, _)| i)
        .filter(|i| {
            i.checked_sub(1)
                .and_then(|before| bytes.get(before))
                .is_none_or(|b| !b.is_ascii_alphanumeric() && *b != b'_' && *b != b'.')
        })
        .collect()
}

/// `code` with each call of its own of `call` replaced by `local`.
fn replace_calls(code: &str, call: &str, local: &str) -> String {
    let mut out = String::new();
    let mut last = 0;
    for at in calls(code, call) {
        out.push_str(code.get(last..at).unwrap_or_default());
        out.push_str(local);
        last = at + call.len();
    }
    out.push_str(code.get(last..).unwrap_or_default());
    out
}

#[cfg(test)]
#[path = "../../tests/utils/hoist_tests.rs"]
mod hoist_tests;
