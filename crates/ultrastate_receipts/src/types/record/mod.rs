// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The text of a receipt or record.
//!
//! A record names each thing it depends on in a line ``- <kind> `<name>`: `<value>` ``. Its last
//! line is `Content: <sha256>`, over every byte above that line.

mod record_named;

use std::path::Path;

use crate::utils::hash::sha256;
use crate::utils::text_files::read_record;
use crate::{Kind, NamedLine, ReceiptError};

/// The start of a record's last line, which holds the SHA-256 of the text above it.
const CONTENT: &str = "Content: ";

/// The text of a receipt or record, as its bytes give it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    text: String,
}

impl Record {
    /// The record whose text is `text`.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }

    /// The record in `file`, its bytes as they are; `None` without the file.
    pub fn read(file: &Path) -> Result<Option<Self>, ReceiptError> {
        Ok(read_record(file)?.map(Self::new))
    }

    /// The record's text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// `text`, which ends in a line break, with the line of its own SHA-256 below it.
    pub fn seal(text: &str) -> Result<String, ReceiptError> {
        if !text.ends_with('\n') {
            return Err(ReceiptError::invalid(
                "the text of a receipt ends in a line break",
            ));
        }
        Ok(format!("{text}{CONTENT}{}\n", sha256(text)))
    }

    /// Why the record is not as it was written, as the end of a sentence; `None` if it is.
    #[must_use]
    pub fn edited(&self) -> Option<&'static str> {
        let bytes = self.text.as_bytes();
        let length = CONTENT.len() + 64 + 1;
        let Some(start) = bytes.len().checked_sub(length) else {
            return Some("its last line holds no SHA-256 of its text");
        };
        let last = &bytes[start..];
        let hex = &last[CONTENT.len()..length - 1];
        let sealed = last.starts_with(CONTENT.as_bytes())
            && last.ends_with(b"\n")
            && hex.iter().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            && (start == 0 || bytes[start - 1] == b'\n');
        if !sealed {
            return Some("its last line holds no SHA-256 of its text");
        }
        if *hex != *sha256(&bytes[..start]).as_bytes() {
            return Some("its text does not have the SHA-256 its last line holds");
        }
        None
    }

    /// What the record depends on: each line ``- <kind> `<name>`: `<value>` ``, in order.
    #[must_use]
    pub fn named(&self) -> Vec<NamedLine> {
        record_named::named(&self.text)
    }

    /// One sentence for each thing the record names whose value in the checkout, `current(kind,
    /// name)`, is another, or `None` for a thing the checkout lacks.
    pub fn differences(
        &self,
        mut current: impl FnMut(Kind, &str) -> Option<String>,
    ) -> Vec<String> {
        let mut found = Vec::new();
        for line in self.named() {
            let (kind, name, value) = (line.kind(), line.name(), line.value());
            match current(kind, name) {
                None => found.push(format!("{kind} `{name}` is not in the checkout")),
                Some(now) if now != value => found.push(differs(kind, name, value, &now)),
                Some(_) => {}
            }
        }
        found
    }
}

/// The sentence for a thing whose value in the checkout, `now`, is not the `value` a record names.
pub(crate) fn differs(kind: Kind, name: &str, value: &str, now: &str) -> String {
    format!(
        "{kind} `{name}` differs: the receipt names {}, the checkout has {}",
        first_twelve(value),
        first_twelve(now)
    )
}

/// The first twelve characters of `value`.
fn first_twelve(value: &str) -> String {
    value.chars().take(12).collect()
}
