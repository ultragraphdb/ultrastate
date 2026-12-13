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
            if count_calls(&code, &call) >= 2 && !uses(&code, &local) {
                code = code.replace(&call, &local);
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

/// The occurrences of `call` in `code` that are not the tail of a longer name.
fn count_calls(code: &str, call: &str) -> usize {
    let bytes = code.as_bytes();
    code.match_indices(call)
        .filter(|(i, _)| {
            i.checked_sub(1)
                .and_then(|before| bytes.get(before))
                .is_none_or(|b| !b.is_ascii_alphanumeric() && *b != b'_')
        })
        .count()
}
