// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Parsed `rocq/core.txt` configuration for a generated Rust core.

use crate::ReceiptError;

/// Reserved directives accepted and passed over in `rocq/core.txt`.
const RESERVED_DIRECTIVES: [&str; 6] = ["cluster", "set", "search", "covered", "still", "restart"];

/// The parsed `crate` and single `instance` declarations of `rocq/core.txt`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreConfig {
    crate_name: String,
    instance: String,
}

impl CoreConfig {
    /// Parses `text` as a `rocq/core.txt` file, rejecting missing or duplicate `crate` lines,
    /// missing or second `instance` lines, backticks in `instance`, and unknown directives.
    pub fn parse(text: &str) -> Result<Self, ReceiptError> {
        let mut crate_name: Option<String> = None;
        let mut instance: Option<String> = None;
        for raw in text.lines() {
            let line = raw.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            let (keyword, rest) = match line.split_once(char::is_whitespace) {
                Some((keyword, rest)) => (keyword, rest.trim()),
                None => (line, ""),
            };
            match keyword {
                "crate" => set_crate(&mut crate_name, rest)?,
                "instance" => set_instance(&mut instance, rest)?,
                other if RESERVED_DIRECTIVES.contains(&other) => {}
                other => {
                    return Err(ReceiptError::invalid(format!(
                        "core.txt has unknown directive `{other}`"
                    )));
                }
            }
        }
        let crate_name = crate_name
            .ok_or_else(|| ReceiptError::invalid("core.txt is missing a `crate` line"))?;
        let instance = instance
            .ok_or_else(|| ReceiptError::invalid("core.txt is missing an `instance` line"))?;
        Ok(Self {
            crate_name,
            instance,
        })
    }

    /// The generated core crate name declared by `crate`.
    #[must_use]
    pub fn crate_name(&self) -> &str {
        &self.crate_name
    }

    /// The `Constants` instance expression declared by `instance`.
    #[must_use]
    pub fn instance(&self) -> &str {
        &self.instance
    }
}

/// Validates and stores the single `crate` directive.
fn set_crate(slot: &mut Option<String>, rest: &str) -> Result<(), ReceiptError> {
    if slot.is_some() {
        return Err(ReceiptError::invalid(
            "core.txt declares a second `crate` line",
        ));
    }
    if !is_crate_name(rest) {
        return Err(ReceiptError::invalid(format!(
            "core.txt has invalid crate name `{rest}`"
        )));
    }
    *slot = Some(rest.to_owned());
    Ok(())
}

/// Validates and stores the single `instance` directive.
fn set_instance(slot: &mut Option<String>, rest: &str) -> Result<(), ReceiptError> {
    if slot.is_some() {
        return Err(ReceiptError::invalid(
            "core.txt declares a second `instance` line",
        ));
    }
    if rest.is_empty() {
        return Err(ReceiptError::invalid(
            "core.txt has an empty `instance` line",
        ));
    }
    if rest.contains('`') {
        return Err(ReceiptError::invalid(
            "core.txt `instance` line must not contain backticks",
        ));
    }
    if !is_valid_instance(rest) {
        return Err(ReceiptError::invalid(format!(
            "core.txt `instance` expression `{rest}` must be a constructor applied to integer or boolean literals"
        )));
    }
    *slot = Some(rest.to_owned());
    Ok(())
}

/// Accepts `<ident>` followed by zero or more integer literals, `(-<digits>)`, `true`, or `false`.
fn is_valid_instance(expr: &str) -> bool {
    let mut parts = expr.split_whitespace();
    let Some(ctor) = parts.next() else {
        return false;
    };
    if !is_crate_name(ctor) {
        return false;
    }
    parts.all(is_literal_arg)
}

fn is_literal_arg(tok: &str) -> bool {
    if matches!(tok, "true" | "false") {
        return true;
    }
    let digits = tok
        .strip_prefix("(-")
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(tok);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

/// Whether `name` is a valid non-empty ASCII Rust crate identifier (not lone `_`).
fn is_crate_name(name: &str) -> bool {
    let Some(first) = name.bytes().next() else {
        return false;
    };
    name != "_"
        && (first.is_ascii_alphabetic() || first == b'_')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}
