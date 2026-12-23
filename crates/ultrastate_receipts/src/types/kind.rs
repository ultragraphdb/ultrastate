// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt::{self, Display, Formatter};

/// What a record names in one of its lines: a file of the specification, the core of a crate, a
/// file of a proof or of the library it shares with others, a row of `conformance/expected.tsv`,
/// the version of a tool, a list of axioms, or a list of refused errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A model's configuration.
    Configuration,
    /// A module of the specification.
    Module,
    /// A generated crate's core.
    Core,
    /// A file of a proof's folder.
    Proof,
    /// A file of the shared Rocq library.
    Library,
    /// A row of the conformance gate's table.
    Row,
    /// The version of a tool.
    Version,
    /// The list of the axioms a Rocq proof may rest on.
    Axioms,
    /// A list of the errors a check refuses.
    RefusedErrors,
}

impl Kind {
    /// Every kind, in the order the records' format lists them.
    pub const ALL: [Self; 9] = [
        Self::Configuration,
        Self::Module,
        Self::Core,
        Self::Proof,
        Self::Library,
        Self::Row,
        Self::Version,
        Self::Axioms,
        Self::RefusedErrors,
    ];

    /// The kind as a record writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Configuration => "Configuration",
            Self::Module => "Module",
            Self::Core => "Core",
            Self::Proof => "Proof",
            Self::Library => "Library",
            Self::Row => "Row",
            Self::Version => "Version",
            Self::Axioms => "Axioms",
            Self::RefusedErrors => "Refused errors",
        }
    }

    /// The kind a record writes as `text`; `None` for none.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == text)
    }
}

impl Display for Kind {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
