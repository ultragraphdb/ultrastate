// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// What a generated crate's documentation calls the node it implements, by the module that
/// defines its `Step`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrateSubject {
    title: String,
    plain_title: String,
    short: String,
    noun: String,
}

/// The subjects of the specifications this repository generates, by module: title in
/// Markdown, title in plain text, short title, and the noun for one node.
const KNOWN: [(&str, &str, &str, &str, &str); 1] = [(
    "SynodPriest",
    "The Synod priest of *The Part-Time Parliament*",
    "The Synod priest of The Part-Time Parliament",
    "The Synod priest",
    "priest",
)];

impl CrateSubject {
    /// The subject of the node specification `module`: its entry in the generator's table, or
    /// "the node" for a module the table lacks.
    #[must_use]
    pub fn of(module: &str) -> Self {
        let found = KNOWN.iter().find(|(m, ..)| *m == module);
        let (title, plain, short, noun) = found.map_or(
            ("The node", "The node", "The node", "node"),
            |(_, title, plain, short, noun)| (*title, *plain, *short, *noun),
        );
        Self {
            title: title.to_owned(),
            plain_title: plain.to_owned(),
            short: short.to_owned(),
            noun: noun.to_owned(),
        }
    }

    /// The title, in Markdown: `The Synod priest of *The Part-Time Parliament*`.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The title in plain text, for the manifest.
    #[must_use]
    pub fn plain_title(&self) -> &str {
        &self.plain_title
    }

    /// The short title: `The Synod priest`.
    #[must_use]
    pub fn short(&self) -> &str {
        &self.short
    }

    /// The noun for one node: `priest`.
    #[must_use]
    pub fn noun(&self) -> &str {
        &self.noun
    }
}
