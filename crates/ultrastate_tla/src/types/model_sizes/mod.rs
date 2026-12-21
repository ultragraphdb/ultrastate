// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;
use std::path::Path;

use crate::LoadError;

/// The sizes a core is generated for: an integer for each integer constant of the model, up to
/// `i64`, which `tla-rs` does not hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelSizes {
    name: String,
    values: BTreeMap<String, i64>,
}

impl ModelSizes {
    /// The sizes `values`, from the file or source `name`.
    #[must_use]
    pub fn new(name: &str, values: BTreeMap<String, i64>) -> Self {
        Self {
            name: name.to_owned(),
            values,
        }
    }

    /// The sizes the file `path` gives, written as a configuration gives constants: the keyword
    /// `CONSTANT` or `CONSTANTS`, then `Name = 65536` for each, with TLA+'s comments.
    ///
    /// # Errors
    /// [`LoadError::Sizes`] when the file cannot be read, gives anything but integer constants, or
    /// gives one twice.
    pub fn read(path: &Path) -> Result<Self, LoadError> {
        let name = path.file_name().unwrap_or(path.as_os_str());
        let name = name.to_string_lossy();
        let refuse = |message: String| LoadError::Sizes {
            file: name.clone().into_owned(),
            message,
        };
        let text = std::fs::read_to_string(path).map_err(|error| refuse(error.to_string()))?;
        let text = without_comments(&text).replace('=', " = ");
        let mut words = text.split_whitespace().peekable();
        let mut values = BTreeMap::new();
        if !words.next().is_some_and(is_keyword) {
            return Err(refuse("the keyword CONSTANTS expected first".to_owned()));
        }
        while let Some(word) = words.next() {
            if is_keyword(word) {
                continue;
            }
            let is_name = word.starts_with(|c: char| c.is_ascii_alphabetic())
                && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if !is_name || words.peek() != Some(&"=") {
                return Err(refuse(format!("{word}: only constants, as `N = 3`")));
            }
            let _equals = words.next();
            let value = words.next().unwrap_or_default();
            let size = value
                .parse()
                .map_err(|_| refuse(format!("{word} = {value}: only integers, up to 2^63 - 1")))?;
            if values.insert(word.to_owned(), size).is_some() {
                return Err(refuse(format!("the constant {word} given twice")));
            }
        }
        Ok(Self::new(&name, values))
    }

    /// The file or source that gives the sizes.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The size of each constant, by its name.
    #[must_use]
    pub fn values(&self) -> &BTreeMap<String, i64> {
        &self.values
    }
}

fn is_keyword(word: &str) -> bool {
    matches!(word, "CONSTANT" | "CONSTANTS")
}

/// `text` without its comments: `\*` to the end of a line, and `(* .. *)`, which nest.
fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0_usize;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if rest.starts_with("(*") {
            depth += 1;
            rest = &rest[2..];
        } else if depth > 0 && rest.starts_with("*)") {
            depth -= 1;
            out.push(' ');
            rest = &rest[2..];
        } else if depth == 0 && rest.starts_with("\\*") {
            rest = rest.find('\n').map_or("", |at| &rest[at..]);
        } else {
            if depth == 0 {
                out.push(c);
            }
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}
