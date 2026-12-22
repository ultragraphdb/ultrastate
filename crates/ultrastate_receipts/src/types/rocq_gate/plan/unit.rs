// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

/// A module that Rocq compiles, by the folder it is compiled in and its name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(in crate::types::rocq_gate) enum UnitId {
    /// A file of the shared library, by its path there without `.v`.
    Library(String),
    /// A file of the proof, by its name without `.v`, whatever its folder.
    Proof(String),
    /// A file of the comparison's cases, by its name without `.v`.
    Case(String),
}

/// A file that may give a unit: the only one, or one of the attempts at a lemma.
#[derive(Clone, Debug)]
pub(in crate::types::rocq_gate) struct Candidate {
    /// Its path from the folder that holds it: the library, `rocq/` or that of the cases.
    pub(in crate::types::rocq_gate) file: String,
    pub(in crate::types::rocq_gate) text: Vec<u8>,
    /// The units it requires directly.
    pub(in crate::types::rocq_gate) needs: BTreeSet<UnitId>,
    /// Why it cannot be compiled: it requires a file that is no unit.
    pub(in crate::types::rocq_gate) stray: Option<String>,
}

impl Candidate {
    pub(in crate::types::rocq_gate) const fn new(file: String, text: Vec<u8>) -> Self {
        Self {
            file,
            text,
            needs: BTreeSet::new(),
            stray: None,
        }
    }
}

/// A module to compile, with the files that may give it in the order to try them.
#[derive(Clone, Debug)]
pub(in crate::types::rocq_gate) struct Unit {
    pub(in crate::types::rocq_gate) candidates: Vec<Candidate>,
    /// Whether the unit is a lemma, whose files take each other's place.
    pub(in crate::types::rocq_gate) is_lemma: bool,
}
