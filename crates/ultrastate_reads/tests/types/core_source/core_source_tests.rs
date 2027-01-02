// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_reads::{CoreSource, SourceError};

const NODE: &str = "pub struct Node { pub(crate) a: u8, pub(crate) b: u8 }";

fn parse(text: &str) -> Result<CoreSource, SourceError> {
    CoreSource::parse(&[("node.rs", NODE), ("step.rs", text)])
}

/// Why the reads of `step`, written as `text`, are not told.
fn shape(text: &str) -> String {
    parse(text).unwrap().arm_reads().unwrap_err().to_string()
}

#[test]
pub fn a_file_that_does_not_parse_is_named() {
    let error = parse("fn step(").err().unwrap();
    assert!(error.to_string().starts_with("step.rs does not parse: "));
}

#[test]
pub fn the_core_has_one_node_with_named_fields() {
    assert_eq!(parse("").unwrap().fields(), ["a", "b"]);
    let error = |text| {
        CoreSource::parse(&[("a.rs", text)])
            .err()
            .unwrap()
            .to_string()
    };
    assert_eq!(
        error("struct Other { a: u8 }"),
        "no struct Node with fields"
    );
    assert_eq!(error("struct Node(u8);"), "Node has no named fields");
    assert_eq!(
        error("struct Node { a: u8 } struct Node { b: u8 }"),
        "two types Node"
    );
}

#[test]
pub fn the_core_has_one_step() {
    assert_eq!(shape(""), "step is missing");
    assert_eq!(
        shape("fn step(s: Node, e: E) {} fn step(s: Node, e: E) {}"),
        "step is missing"
    );
}

#[test]
pub fn step_is_one_match_of_its_event() {
    assert_eq!(
        shape("fn step((s, t): Node, e: E) -> O { match e {} }"),
        "step has a parameter that is a pattern"
    );
    assert_eq!(
        shape("fn step(s: Node) -> O { s }"),
        "step does not take a node and an event"
    );
    assert_eq!(
        shape("fn step(s: Node, e: E) -> O { s }"),
        "step is not one match"
    );
    assert_eq!(
        shape("fn step(s: Node, e: E) -> O { match s.a { E::A => s } }"),
        "step does not match its event"
    );
}

#[test]
pub fn an_arm_of_step_has_no_guard() {
    assert_eq!(
        shape("fn step(s: Node, e: E) -> O { match e { E::A if s.a == 0 => s } }"),
        "step has an arm with a guard"
    );
}

#[test]
pub fn an_arm_of_step_names_its_variant() {
    for pat in ["_", "x", "Event(x)", "E::A | _"] {
        assert_eq!(
            shape(&format!(
                "fn step(s: Node, e: E) -> O {{ match e {{ {pat} => s }} }}"
            )),
            "step has an arm without a variant",
            "{pat}"
        );
    }
}

#[test]
fn every_form_of_variant_names_an_arm() {
    let source = parse(
        "fn step(s: Node, e: E) -> O { match e {
            E::Unit => s,
            Event(E::Record { x, .. }) => s,
            (E::Tuple(x)) => s,
            E::One | Event(E::Two) => s,
        } }",
    );
    let arms = source.unwrap().arm_reads().unwrap();
    let tags: Vec<&str> = arms.iter().map(ultrastate_reads::ArmReads::tag).collect();
    assert_eq!(tags, ["Unit", "Record", "Tuple", "One", "Two"]);
}

#[test]
pub fn a_getter_is_a_method_of_node_with_one_expression() {
    let source = parse(
        "impl Node {
            const ZERO: u8 = 0;
            fn a(&self) -> i32 { i32::from(self.a) }
            fn both(&self) -> bool { self.a == self.b }
            fn with(&self, x: u8) -> u8 { self.a }
            fn long(&self) -> u8 { let x = self.a; x }
        }
        impl core::fmt::Debug for Node { fn fmt(&self) -> u8 { self.b } }
        impl Other { fn b(&self) -> u8 { self.b } }",
    )
    .unwrap();
    let reads = |name: &str| {
        let reads = source.getter_reads(name)?;
        assert_eq!(reads.whole(), None);
        Some(reads.fields().iter().cloned().collect::<Vec<_>>())
    };
    assert_eq!(reads("a"), Some(vec!["a".to_owned()]));
    assert_eq!(reads("both"), Some(vec!["a".to_owned(), "b".to_owned()]));
    for other in ["with", "long", "fmt", "b", "new"] {
        assert_eq!(reads(other), None, "{other}");
    }
}

#[test]
pub fn forbids_unsafe_requires_crate_level_inner_attribute() {
    let body = "pub struct Node { pub(crate) a: u8 }";
    let yes_single = format!("#![no_std]\n#![forbid(unsafe_code)]\n{body}");
    assert!(CoreSource::parse(&[("src/lib.rs", &yes_single)])
        .unwrap()
        .forbids_unsafe());

    let yes_multi = format!("#![no_std]\n#![forbid(missing_docs, unsafe_code)]\n{body}");
    assert!(CoreSource::parse(&[("src/lib.rs", &yes_multi)])
        .unwrap()
        .forbids_unsafe());

    let omitted = format!("#![no_std]\n{body}");
    assert!(!CoreSource::parse(&[("src/lib.rs", &omitted)])
        .unwrap()
        .forbids_unsafe());

    let outer_only = format!("#![no_std]\n#[forbid(unsafe_code)]\n{body}");
    assert!(!CoreSource::parse(&[("src/lib.rs", &outer_only)])
        .unwrap()
        .forbids_unsafe());
}
