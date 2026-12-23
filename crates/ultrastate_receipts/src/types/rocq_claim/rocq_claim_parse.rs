// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Reading the claims of a record's text.

use crate::types::crate_receipt::Key;
use crate::{Kind, ReceiptError, RocqClaim};

/// What the line of a claim starts with.
const STARTS: [&str; 3] = ["- Comparison ", "- Lemma ", "- Theorem "];

impl RocqClaim {
    /// Each claim of a record's `text`, in order; an error for a line that starts like a claim
    /// and is not written as one.
    pub fn read_all(text: &str) -> Result<Vec<Self>, ReceiptError> {
        text.split('\n')
            .filter(|line| STARTS.iter().any(|start| line.starts_with(start)))
            .map(|line| {
                Self::parse(line)
                    .ok_or_else(|| ReceiptError::invalid(format!("no claim is written `{line}`")))
            })
            .collect()
    }

    /// The claim whose line is `line`, exactly as its `Display` writes it; `None` for another
    /// line.
    #[must_use]
    pub fn parse(line: &str) -> Option<Self> {
        let claim = if let Some(rest) = line.strip_prefix("- Comparison of ") {
            let (cases, rest) = cases(rest)?;
            Self::comparison(cases, sources(rest)?)
        } else if let Some(rest) = line.strip_prefix("- Lemma ") {
            let (name, file, names) = proved(rest)?;
            Self::lemma(name, file, names)
        } else {
            let (name, file, names) = proved(line.strip_prefix("- Theorem ")?)?;
            Self::theorem(name, file, names)
        };
        claim.ok().filter(|claim| claim.to_string() == line)
    }
}

/// The text between the backtick `text` starts with and the next one, and what follows it.
fn quoted(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix('`')?.split_once('`')
}

/// The cases ``<count> `<name>`, …`` at the start of `text`, and what follows them.
fn cases(mut text: &str) -> Option<(Vec<(String, u64)>, &str)> {
    let mut found = Vec::new();
    loop {
        let (count, rest) = text.split_once(' ')?;
        let (name, rest) = quoted(rest)?;
        found.push((name.to_owned(), count.parse().ok()?));
        match rest.strip_prefix(", ") {
            Some(more) => text = more,
            None => return Some((found, rest)),
        }
    }
}

/// The name, the file and the further files of ``<name> by <file>: Proof <file>, …``.
fn proved(text: &str) -> Option<(&str, &str, Vec<String>)> {
    let (name, rest) = quoted(text)?;
    let (file, rest) = quoted(rest.strip_prefix(" by ")?)?;
    let names = sources(rest)?
        .into_iter()
        .map(|(kind, each)| (kind == Kind::Proof).then_some(each))
        .collect::<Option<Vec<String>>>()?;
    Some((name, file, names))
}

/// The files of ``: <kind> `<name>`, …; <kind> …``, or none where `text` is empty.
fn sources(text: &str) -> Option<Vec<Key>> {
    let mut found = Vec::new();
    if text.is_empty() {
        return Some(found);
    }
    for part in text.strip_prefix(": ")?.split("; ") {
        let (kind, names) = part.split_once(" `")?;
        let kind = Kind::parse(kind)?;
        for name in names.strip_suffix('`')?.split("`, `") {
            found.push((kind, name.to_owned()));
        }
    }
    Some(found)
}
