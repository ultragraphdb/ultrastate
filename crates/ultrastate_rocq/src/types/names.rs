// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

/// Words Rocq reserves, and names of the shared library and of the generated files that a
/// specification's own must not hide.
const TAKEN: &[&str] = &[
    "as",
    "at",
    "by",
    "cofix",
    "else",
    "end",
    "exists",
    "exists2",
    "fix",
    "for",
    "forall",
    "fun",
    "if",
    "in",
    "let",
    "match",
    "mod",
    "return",
    "then",
    "using",
    "where",
    "with",
    "Prop",
    "Set",
    "SProp",
    "Type",
    "Section",
    "Variable",
    "Definition",
    "Lemma",
    "Proof",
    "Qed",
    "bool",
    "nat",
    "list",
    "true",
    "false",
    "negb",
    "andb",
    "orb",
    "forallb",
    "existsb",
    "map",
    "filter",
    "flat_map",
    "length",
    "fst",
    "snd",
    "pair",
    "nil",
    "cons",
    "node",
    "out",
    "mkNode",
    "mkOut",
    "mkState",
    "mkConstants",
    "NodeOut",
    "State",
    "StateX",
    "Constants",
    "Assumptions",
    "Machine",
    "Reachable",
    "Take",
    "Next",
    "Init",
    "Moves",
    "Invariant",
    "upd",
    "mem",
    "members",
    "Member",
    "card",
    "majb",
    "MajP",
    "subsetb",
    "subsets",
    "SubsetOf",
    "choose",
    "zr",
    "bools",
    "Z",
    "St",
    "len",
    "nilb",
    "elt",
    "Same",
    "C",
    "st",
    "sx",
    "initX",
    "local_events",
    "den",
    "Node_eqb",
    "Message_eqb",
    "takeX",
    "nextX",
];

/// The names of a translation: one table of global ones, and the local ones of the definition
/// being read.
#[derive(Debug, Default)]
pub(crate) struct Names {
    global: BTreeSet<String>,
    /// Every name the specification may make global: a local one hides none of them.
    foreseen: BTreeSet<String>,
    local: BTreeSet<String>,
}

impl Names {
    /// The names of a specification that may make the names `foreseen` global.
    pub(crate) fn new(foreseen: BTreeSet<String>) -> Self {
        Self {
            foreseen,
            ..Self::default()
        }
    }

    fn is_taken(&self, name: &str) -> bool {
        let executable = name
            .strip_suffix('X')
            .is_some_and(|name| self.global.contains(name));
        TAKEN.contains(&name) || self.global.contains(name) || executable
    }

    /// The global name for `wanted`: itself, or `other` where it is taken, or that with a number.
    pub(crate) fn global(&mut self, wanted: &str, other: &str) -> String {
        let numbered = (1..).map(|n: usize| format!("{other}{n}"));
        let mut candidates = [wanted.to_owned(), other.to_owned()]
            .into_iter()
            .chain(numbered);
        let name = candidates
            .find(|name| !self.is_taken(name))
            .unwrap_or_default();
        let _is_new = self.global.insert(name.clone());
        name
    }

    /// A local name for `wanted` that no global one and no other local one has.
    pub(crate) fn local(&mut self, wanted: &str) -> String {
        let numbered = (0..).map(|n: usize| format!("{wanted}{n}"));
        let mut candidates = std::iter::once(wanted.to_owned()).chain(numbered);
        let is_free = |name: &String| {
            !self.is_taken(name) && !self.foreseen.contains(name) && !self.local.contains(name)
        };
        let name = candidates.find(is_free).unwrap_or_default();
        let _is_new = self.local.insert(name.clone());
        name
    }

    /// Forgets the local names, and returns them for [`Names::resume`].
    pub(crate) fn begin(&mut self) -> BTreeSet<String> {
        std::mem::take(&mut self.local)
    }

    /// The local names, which [`Names::resume`] takes up again.
    pub(crate) fn snapshot(&self) -> BTreeSet<String> {
        self.local.clone()
    }

    /// Takes up the local names `local` again.
    pub(crate) fn resume(&mut self, local: BTreeSet<String>) {
        self.local = local;
    }
}
