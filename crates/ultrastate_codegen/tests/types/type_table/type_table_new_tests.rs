// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The checked constructors of the Synod's structs: `try_new` of a record and
//! `try_from_elements` of a bitset struct.

use std::sync::OnceLock;

use ultrastate_codegen::{GeneratedCrate, Generator, TypeItem};

use crate::utils_tests::synod_model;

fn generated() -> &'static GeneratedCrate {
    static CRATE: OnceLock<GeneratedCrate> = OnceLock::new();
    CRATE.get_or_init(|| Generator::new(synod_model(), true).generate().unwrap())
}

/// The definition of the type `name`, among the crate's types and the cluster's.
fn def(name: &str) -> &'static str {
    let g = generated();
    let cluster = g.cluster().map(|c| c.types()).unwrap_or_default();
    g.types()
        .iter()
        .chain(cluster)
        .find(|t| t.name() == name)
        .map(TypeItem::def)
        .unwrap_or_else(|| panic!("no type {name}"))
}

#[test]
fn a_record_refuses_each_field_outside_its_domain() {
    let node = def("Node");
    for part in [
        "    pub fn try_new(me: i32, outcome: i32, last_tried: i32, prev_bal: i32, prev_dec: i32, \
         next_bal: i32, status: Status, prev_votes: [VoteSlot; 3], quorum: Set, voters: Set, \
         decree: i32) -> Option<Self> {",
        // `me` lies in `Priest`, which admits no sentinel; `outcome` in `OptDecree`, which
        // admits -1; a `Set` holds only elements of `Priest`.
        "        let valid = (0..=2).contains(&me) && (-1..=1).contains(&outcome) && \
         (-1..=1).contains(&last_tried) && (-1..=1).contains(&prev_bal) && \
         (-1..=1).contains(&prev_dec) && (-1..=1).contains(&next_bal) && (quorum & !7) == 0 \
         && (voters & !7) == 0 && (-1..=1).contains(&decree);\n        if !valid {\n            \
         return None;\n        }\n",
        "Some(Self { me: narrow(me), outcome: narrow(outcome),",
        " status, prev_votes, quorum, voters, decree: narrow(decree) })",
        "    #[expect(clippy::too_many_arguments, reason = \"a parameter per field\")]\n",
        "    /// The record of these field values; `None` when one lies outside its set.\n",
    ] {
        assert!(node.contains(part), "{part} in\n{node}");
    }
    let constructor = node.find("pub fn try_new").unwrap();
    assert!(constructor < node.find("pub fn me(").unwrap(), "{node}");
}

#[test]
fn a_record_with_a_sentinel_admits_it_and_only_it_outside_its_fields() {
    let slot = def("VoteSlot");
    for part in [
        "    pub fn try_new(got: bool, bal: i32, dec: i32) -> Option<Self> {",
        // `got` lies in `{TRUE}`: FALSE only with the fields of `NoVote`.
        "        let valid = (got && (-1..=1).contains(&bal) && (-1..=1).contains(&dec)) || (!got \
         && bal == -1 && dec == -1);",
        "        Some(Self { got, bal: narrow(bal), dec: narrow(dec) })",
        "`None` unless each lies in its set or the record is\n    /// `NoVote`.",
    ] {
        assert!(slot.contains(part), "{part} in\n{slot}");
    }
    assert!(!slot.contains("too_many_arguments"), "{slot}");
}

#[test]
fn a_record_whose_fields_hold_only_values_of_their_sets_checks_nothing() {
    let out = def("NodeOut");
    for part in [
        "never `None`, as every value of each field's type lies in\n    /// its set.",
        "    pub fn try_new(node: Node, out: Option<Message>) -> Option<Self> {\n        \
         Some(Self { node, out })\n    }",
    ] {
        assert!(out.contains(part), "{part} in\n{out}");
    }
}

#[test]
fn a_bitset_struct_builds_from_elements_and_refuses_one_outside_its_domain() {
    let set = def("BallotDecreeSet");
    for part in [
        "    /// The set of `elements`; `None` when one lies outside `0..1 \\X 0..1`.\n    \
         #[must_use]\n    pub fn try_from_elements(elements: impl IntoIterator<Item = (i32, \
         i32)>) -> Option<Self> {",
        "            let i = Self::index_of(x)?;",
        "            let word = words.get_mut(i / 8)?;",
    ] {
        assert!(set.contains(part), "{part} in\n{set}");
    }
    let messages = def("MessageSet");
    for part in [
        "pub fn try_from_elements(elements: impl IntoIterator<Item = Message>) -> Option<Self> {",
        "        let mut words = [0; 4];",
        "            let i = x.index()?;",
    ] {
        assert!(messages.contains(part), "{part} in\n{messages}");
    }
    assert!(
        set.find("pub fn try_from_elements").unwrap() < set.find("pub fn contains").unwrap(),
        "{set}"
    );
}
