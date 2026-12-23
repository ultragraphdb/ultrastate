// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// What a claim of a Rocq proof record is about.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RocqSubject {
    /// The translation agrees with the specification on the cases compared: how many of each
    /// kind.
    Comparison(Vec<(String, u64)>),
    /// Rocq accepted a lemma.
    Lemma {
        /// The lemma's name.
        name: String,
        /// The file that proved it, an attempt or one written by hand, from the folder `rocq/`.
        file: String,
    },
    /// Rocq accepted the theorem.
    Theorem {
        /// The theorem's name.
        name: String,
        /// The file that proved it, from the folder `rocq/`.
        file: String,
    },
}

impl RocqSubject {
    /// Whether a record holds only one of the two: both are the comparison, both the theorem, or
    /// both a lemma of one name.
    #[must_use]
    pub fn replaces(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Comparison(_), Self::Comparison(_))
            | (Self::Theorem { .. }, Self::Theorem { .. }) => true,
            (Self::Lemma { name, .. }, Self::Lemma { name: known, .. }) => name == known,
            (Self::Comparison(_) | Self::Lemma { .. } | Self::Theorem { .. }, _) => false,
        }
    }

    /// The file that proved a lemma or the theorem; `None` for the comparison.
    #[must_use]
    pub fn file(&self) -> Option<&str> {
        match self {
            Self::Comparison(_) => None,
            Self::Lemma { file, .. } | Self::Theorem { file, .. } => Some(file),
        }
    }
}
