// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// What a Rocq proof is about: the text the specification is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RocqSource {
    /// A TLA+ specification, of which the Rocq text is a translation.
    Tla,
    /// The Rocq text itself, without a TLA+ specification.
    Rocq,
}

impl RocqSource {
    /// The source that the text of a `proof.txt` declares: the Rocq text where a line holds the
    /// two words `source rocq`, else a TLA+ specification.
    #[must_use]
    pub fn of(proof: &str) -> Self {
        let declared = |line: &str| line.split_whitespace().eq(["source", "rocq"]);
        if proof.lines().any(declared) {
            Self::Rocq
        } else {
            Self::Tla
        }
    }
}
