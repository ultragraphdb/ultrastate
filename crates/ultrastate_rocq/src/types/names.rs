// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::{BTreeMap, BTreeSet};

use crate::types::ir::Set;

/// Words Rocq reserves, and names of the shared library and of the generated files that a
/// specification's own must not hide.
const TAKEN: &[&str] = &[
    "as",
    "at",
    "by",
    "is",
    "of",
    "Axiom",
    "CoFixpoint",
    "Eval",
    "Fixpoint",
    "Hypothesis",
    "Parameter",
    "Theorem",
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
    "d_nil",
    "d_nil_left",
    "tabulate",
    "look",
    "is_table",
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
    "In",
    "Event",
    "Message",
    "NodeEq",
    "LocalEventOK",
    "MessageOK",
    "of_message",
    "to_of",
    "decides",
    "successors",
    "list_eqb",
    "pair_eqb",
    "mkStateX",
    "guard_ok",
    "init_ok",
    "take_sound",
    "take_complete",
    "next_sound",
    "next_complete",
    "local_events_ok",
    "equal",
];

/// The endings that the generated text gives a name to make another: `fooX` computes `foo`,
/// `NodeOK` is the domain of `Node`, `Node_eqb` its equality, `foo_ok` a proof of it.
const ENDINGS: &[&str] = &["X", "OK", "_eqb", "_ok", "X_ok", "_eqb_ok"];

/// The first letters of the variables that the generated text binds: `forall q, ...`, `a1`,
/// `x0`. A global name of one of these letters and digits would be hidden by them.
const BOUND: &str = "abefgmpqrtxy";

/// The names of a translation: one table of global ones, and the local ones of the definition
/// being read.
#[derive(Debug, Default)]
pub(crate) struct Names {
    global: BTreeSet<String>,
    /// Every name the specification may make global: a local one hides none of them.
    foreseen: BTreeSet<String>,
    /// The local names, each with the set its variable ranges over where one is known.
    local: BTreeMap<String, Option<Set>>,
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
        let made = ENDINGS.iter().any(|ending| {
            let base = name.strip_suffix(ending);
            base.is_some_and(|base| self.global.contains(base))
                || self.global.contains(&format!("{name}{ending}"))
        });
        let record = name.strip_prefix("mk");
        let made = made || record.is_some_and(|record| self.global.contains(record));
        TAKEN.contains(&name) || self.global.contains(name) || made
    }

    /// The global name for `wanted`: itself, or `other` where it is taken, or that with a number.
    /// A name that a variable of the generated text could hide is taken.
    pub(crate) fn global(&mut self, wanted: &str, other: &str) -> String {
        self.first_free(wanted, other, false)
    }

    /// As [`Names::global`], for a constructor whose name `wanted` the specification also
    /// gives a definition where `is_defined`.
    pub(crate) fn constructor(&mut self, wanted: &str, other: &str, is_defined: bool) -> String {
        self.first_free(wanted, other, is_defined)
    }

    fn first_free(&mut self, wanted: &str, other: &str, is_defined: bool) -> String {
        let (wanted, other) = (legal(wanted), legal(other));
        let numbered = (1..).map(|n: usize| format!("{other}{n}"));
        let mut candidates = [wanted.clone(), other.clone()].into_iter().chain(numbered);
        let is_free = |name: &String| {
            !self.is_taken(name) && !is_bound(name) && !(is_defined && *name == wanted)
        };
        let name = candidates.find(is_free).unwrap_or_default();
        let _is_new = self.global.insert(name.clone());
        name
    }

    /// A local name for `wanted` that no global one and no other local one has.
    pub(crate) fn local(&mut self, wanted: &str) -> String {
        self.with_domain(wanted, None)
    }

    /// As [`Names::local`], for a variable that ranges over `set`.
    pub(crate) fn bound(&mut self, wanted: &str, set: &Set) -> String {
        self.with_domain(wanted, Some(set.clone()))
    }

    fn with_domain(&mut self, wanted: &str, set: Option<Set>) -> String {
        let wanted = legal(wanted);
        let numbered = (0..).map(|n: usize| format!("{wanted}{n}"));
        let mut candidates = std::iter::once(wanted.clone()).chain(numbered);
        let is_free = |name: &String| {
            !self.is_taken(name) && !self.foreseen.contains(name) && !self.local.contains_key(name)
        };
        let name = candidates.find(is_free).unwrap_or_default();
        let _former = self.local.insert(name.clone(), set);
        name
    }

    /// The set that the local variable `name` ranges over, if it is known.
    pub(crate) fn domain(&self, name: &str) -> Option<&Set> {
        self.local.get(name).and_then(Option::as_ref)
    }

    /// Forgets the local names, and returns them for [`Names::resume`].
    pub(crate) fn begin(&mut self) -> BTreeMap<String, Option<Set>> {
        std::mem::take(&mut self.local)
    }

    /// The local names, which [`Names::resume`] takes up again.
    pub(crate) fn snapshot(&self) -> BTreeMap<String, Option<Set>> {
        self.local.clone()
    }

    /// Takes up the local names `local` again.
    pub(crate) fn resume(&mut self, local: BTreeMap<String, Option<Set>>) {
        self.local = local;
    }
}

/// Whether `name` is one of the variables that the generated text binds.
fn is_bound(name: &str) -> bool {
    let mut chars = name.chars();
    let first = chars.next().is_some_and(|first| BOUND.contains(first));
    first && chars.all(|c| c.is_ascii_digit())
}

/// `name` as a name Rocq takes: TLA+ allows a digit first.
fn legal(name: &str) -> String {
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        format!("n{name}")
    } else {
        name.to_owned()
    }
}

/// `name`, a field of a message, as the name of a constructor's argument: one Rocq reserves, or
/// one that a type has, with `_value` after it.
pub(crate) fn argument(name: &str, types: &[&str]) -> String {
    if TAKEN.contains(&name) || types.contains(&name) {
        format!("{name}_value")
    } else {
        legal(name)
    }
}
