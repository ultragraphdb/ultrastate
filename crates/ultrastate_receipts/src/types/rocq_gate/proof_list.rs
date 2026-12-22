// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use crate::utils::text_files::read_text;
use crate::{ReceiptError, RocqSource};

/// What a `proof.txt` names. A line holds a word and what it names; a `#` begins a comment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofList {
    source: RocqSource,
    module: Option<String>,
    properties: Vec<String>,
    configurations: Vec<String>,
}

impl ProofList {
    /// What the file at `path` names; an error for one that cannot be read or that
    /// [`Self::parse`] refuses.
    pub fn read(path: &Path) -> Result<Self, ReceiptError> {
        Self::parse(&read_text(path)?)
            .map_err(|why| ReceiptError::invalid(format!("{}: {why}", path.display())))
    }

    /// What `text` names. An error for a line of other words, for a name given twice, without a
    /// property, for a translated specification without one module, one invariant and a
    /// configuration, and for a specification written in Rocq that names a module or a
    /// configuration.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut found: [Vec<String>; 5] = Default::default();
        for line in text.lines() {
            let words: Vec<&str> = line
                .split('#')
                .next()
                .unwrap_or_default()
                .split_whitespace()
                .collect();
            let [word, name] = words[..] else {
                if words.is_empty() {
                    continue;
                }
                return Err(format!("`{line}` is not a word and a name"));
            };
            let place = ["source", "module", "invariant", "property", "configuration"]
                .iter()
                .position(|known| *known == word)
                .ok_or_else(|| format!("`{word}` is no word of a proof.txt"))?;
            if found[place].iter().any(|known| known == name) {
                return Err(format!("it names the {word} {name} twice"));
            }
            found[place].push(name.to_owned());
        }
        let [sources, modules, invariants, properties, configurations] = found;
        let source = match sources.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            [] => RocqSource::Tla,
            ["rocq"] => RocqSource::Rocq,
            _ => return Err("the only source to name is rocq".to_owned()),
        };
        if let Some(name) = properties.iter().find(|name| !is_name(name)) {
            return Err(format!("`{name}` is no name of a property"));
        }
        if properties.is_empty() {
            return Err("it names no property".to_owned());
        }
        let counts = (modules.len(), invariants.len(), configurations.len());
        match (source, counts) {
            (RocqSource::Tla, (1, 1, 1..)) | (RocqSource::Rocq, (0, 0 | 1, 0)) => {}
            (RocqSource::Tla, _) => {
                return Err("it does not name one module, one invariant and a configuration".into())
            }
            (RocqSource::Rocq, _) => {
                let why = "a specification written in Rocq has no module, no configuration and at \
                           most one invariant";
                return Err(why.to_owned());
            }
        }
        Ok(Self {
            source,
            module: modules.into_iter().next(),
            properties,
            configurations,
        })
    }

    /// What the proof is about.
    #[must_use]
    pub const fn source(&self) -> RocqSource {
        self.source
    }

    /// The TLA+ module of the invariant, of a translated specification.
    #[must_use]
    pub fn module(&self) -> Option<&str> {
        self.module.as_deref()
    }

    /// The properties to prove, by name.
    #[must_use]
    pub fn properties(&self) -> &[String] {
        &self.properties
    }

    /// The configurations to compare the translation at, as paths from the file's folder.
    #[must_use]
    pub fn configurations(&self) -> &[String] {
        &self.configurations
    }
}

/// Whether `text` is a name in Rocq of the ASCII letters, digits, `_` and `'`, and so can stand
/// in a file the gate writes.
#[must_use]
pub fn is_name(text: &str) -> bool {
    let starts = text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
    starts
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '\''))
}
