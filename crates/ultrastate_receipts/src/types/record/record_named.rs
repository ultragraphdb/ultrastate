// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The named lines of a record's text.

use crate::{Kind, NamedLine};

/// Each line ``- <kind> `<name>`: `<value>` `` of `text`, in order. Name and value hold at least
/// one character and no backtick; the line ends after the value's closing backtick.
pub(super) fn named(text: &str) -> Vec<NamedLine> {
    let mut found = Vec::new();
    let mut at = 0;
    while at <= text.len() {
        if let Some((line, length)) = named_at(&text[at..]) {
            found.push(line);
            at += length;
        }
        match text[at..].find('\n') {
            Some(newline) => at += newline + 1,
            None => break,
        }
    }
    found
}

/// The named line at the start of `text`, and how many bytes it takes; `None` without one.
fn named_at(text: &str) -> Option<(NamedLine, usize)> {
    let rest = text.strip_prefix("- ")?;
    let kind = Kind::ALL
        .into_iter()
        .find(|kind| rest.starts_with(&format!("{} `", kind.as_str())))?;
    let rest = &rest[kind.as_str().len() + 2..];
    let name_length = rest.find('`').filter(|length| *length > 0)?;
    let rest = rest[name_length..].strip_prefix("`: `")?;
    let value_length = rest.find('`').filter(|length| *length > 0)?;
    let after = &rest[value_length + 1..];
    if !(after.is_empty() || after.starts_with('\n')) {
        return None;
    }
    let length = text.len() - after.len();
    let name = &text[2 + kind.as_str().len() + 2..][..name_length];
    let line = NamedLine::new(kind, name, &rest[..value_length]);
    Some((line, length))
}
