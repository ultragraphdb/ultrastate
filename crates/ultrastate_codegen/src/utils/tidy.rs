// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Rewrites of printed Rust that drop a widening the expression does not need.

use regex::Regex;

use crate::GenError;

/// `pattern` compiled; an invalid pattern is a fault of the generator.
pub(crate) fn regex(pattern: &str) -> Result<Regex, GenError> {
    Regex::new(pattern)
        .map_err(|error| GenError::Internal(format!("the pattern {pattern}: {error}")))
}

/// Drops the widening an integer field gets for an expression where both sides stay `Int`:
/// `narrow(i32::from(x))` is `x`, and a comparison of two widened fields compares them as stored.
pub(crate) fn tidy(code: &str) -> Result<String, GenError> {
    let narrow = regex(r"narrow\(i32::from\(([A-Za-z_][\w.]*)\)\)")?;
    let code = narrow.replace_all(code, "$1").into_owned();
    let index = regex(r"usize::try_from\(i32::from\(([A-Za-z_][\w.]*)\)\)")?;
    let code = index.replace_all(&code, "usize::try_from($1)").into_owned();
    let cmp =
        regex(r"i32::from\(([A-Za-z_][\w.]*)\) (==|!=|<=|>=|<|>) i32::from\(([A-Za-z_][\w.]*)\)")?;
    let arith = |c: char| matches!(c, '+' | '-' | '*' | '/' | '%');
    let mut out = String::new();
    let mut last = 0;
    for m in cmp.captures_iter(&code) {
        let (Some(whole), Some(left), Some(op), Some(right)) =
            (m.get(0), m.get(1), m.get(2), m.get(3))
        else {
            continue;
        };
        // An arithmetic operand next to the comparison keeps its `i32`: `a < b + 1` must not
        // wrap, and in `a < b.rem_euclid(300)` the method belongs to the right operand.
        let before = code
            .get(..whole.start())
            .and_then(|text| text.trim_end().chars().last())
            .is_some_and(arith);
        let rest = code.get(whole.end()..).unwrap_or_default();
        let after = rest.starts_with('.') || rest.trim_start().chars().next().is_some_and(arith);
        if before || after {
            continue;
        }
        out.push_str(code.get(last..whole.start()).unwrap_or_default());
        out.push_str(&format!(
            "{} {} {}",
            left.as_str(),
            op.as_str(),
            right.as_str()
        ));
        last = whole.end();
    }
    out.push_str(code.get(last..).unwrap_or_default());
    Ok(out)
}

#[cfg(test)]
#[path = "../../tests/utils/tidy_tests.rs"]
mod tidy_tests;
