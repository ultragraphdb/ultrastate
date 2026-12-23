// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use crate::RocqError;

/// The file that says what a proof is generated from.
pub(crate) const PROOF_TEXT: &str = "proof.txt";

/// `proof.txt`: what a proof is generated from. A line holds a word and what it names:
/// `module`, the module of the invariant beside the file; `invariant`, its definition;
/// `property`, a definition to prove invariant; `configuration`, a file to compare the
/// translation at. A `#` begins a comment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofText {
    module: String,
    invariant: String,
    properties: Vec<String>,
    configurations: Vec<String>,
}

impl ProofText {
    /// The text of the file at `path`.
    ///
    /// # Errors
    /// A [`RocqError`] when the file cannot be read, has another line than those above, has not
    /// exactly one `module` and one `invariant`, or has no `property` or no `configuration`.
    pub fn read(path: &Path) -> Result<Self, RocqError> {
        let refuse = |what: &str| RocqError::new(&format!("{}: {what}", path.display()), None);
        let text = std::fs::read_to_string(path).map_err(|error| refuse(&error.to_string()))?;
        Self::parse(&text).map_err(|what| refuse(&what))
    }

    fn parse(text: &str) -> Result<Self, String> {
        let (mut modules, mut invariants) = (Vec::new(), Vec::new());
        let (mut properties, mut configurations) = (Vec::new(), Vec::new());
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or_default();
            let words: Vec<&str> = line.split_whitespace().collect();
            let [kind, value] = words.as_slice() else {
                if words.is_empty() {
                    continue;
                }
                return Err(format!("the line {line:?}, which is not a word and a name"));
            };
            let place = match *kind {
                "module" => &mut modules,
                "invariant" => &mut invariants,
                "property" => &mut properties,
                "configuration" => &mut configurations,
                _ => return Err(format!("the unknown word {kind}")),
            };
            if place.iter().any(|known| known == value) {
                return Err(format!("{kind} {value} twice"));
            }
            place.push((*value).to_owned());
        }
        let ([module], [invariant]) = (modules.as_slice(), invariants.as_slice()) else {
            return Err("not exactly one module and one invariant".to_owned());
        };
        if properties.is_empty() || configurations.is_empty() {
            return Err("no property or no configuration".to_owned());
        }
        Ok(Self {
            module: module.clone(),
            invariant: invariant.clone(),
            properties,
            configurations,
        })
    }

    /// The module of the invariant.
    #[must_use]
    pub fn module(&self) -> &str {
        &self.module
    }

    /// The definition of the invariant.
    #[must_use]
    pub fn invariant(&self) -> &str {
        &self.invariant
    }

    /// The definitions to prove invariant.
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
