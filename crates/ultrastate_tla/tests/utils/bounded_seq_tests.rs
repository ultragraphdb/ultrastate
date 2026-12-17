// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `BSeq` is recognized only as `BoundedSeq`'s definition, and its capacity only as a constant.

use std::path::{Path, PathBuf};

use ultrastate_tla::{Refusal, SubsetCheck, TlaModule};

use crate::utils_tests::process::write_whole;

/// The canonical module.
fn canonical() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tla/BoundedSeq.tla")
}

/// The refusals of a node specification that defines `bseq` and types `q` as `BSeq(0..1, cap)`.
fn refusals(case: &str, bseq: &str, cap: &str) -> Vec<Refusal> {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("bounded_seq")
        .join(case);
    std::fs::create_dir_all(&folder).unwrap();
    let text = format!(
        "---- MODULE Case ----\nEXTENDS Integers\nCONSTANT C\nCap == 2\nCapLet == LET k == 1 IN k\n\
         {bseq}\nNode == [q : BSeq(0..1, {cap})]\nMessage == [tag : {{\"M\"}}, v : 0..1]\n\
         Event == Message\nInitNode(p) == [q |-> <<>>]\n\
         Step(s, e) == CASE e.tag = \"M\" -> [node |-> s, out |-> <<>>]\n====\n"
    );
    let root = folder.join("Case.tla");
    write_whole(&root, text);
    let module = TlaModule::read(&root).unwrap();
    let check = SubsetCheck::node(&module);
    check
        .refusals()
        .iter()
        .map(|e| e.refusal().clone())
        .collect()
}

const CANONICAL: &str = "BSeq(S, n) == UNION {[1..k -> S] : k \\in 0..n}";

#[test]
fn every_copy_of_the_module_equals_the_canonical_one() {
    let text = std::fs::read_to_string(canonical()).unwrap();
    assert!(text.contains(CANONICAL), "{text}");
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for copy in ["lib", "obligations/lib"] {
        let path = fixtures.join(copy).join("BoundedSeq.tla");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text, "{copy}");
    }
}

#[test]
fn the_canonical_definition_is_recognized_whatever_its_names_and_layout() {
    assert_eq!(refusals("canonical", CANONICAL, "2"), vec![]);
    let renamed = "BSeq(T, cap) == UNION { [ 1 .. j -> T ] : j \\in 0 .. cap } \\* a comment";
    assert_eq!(refusals("renamed", renamed, "2"), vec![]);
}

#[test]
pub fn any_other_definition_of_bseq_is_refused() {
    let others = [
        (
            "from_one",
            "BSeq(S, n) == UNION {[1..k -> S] : k \\in 1..n}",
        ),
        (
            "zero_based",
            "BSeq(S, n) == UNION {[0..k -> S] : k \\in 0..n}",
        ),
        ("swapped", "BSeq(n, S) == UNION {[1..k -> S] : k \\in 0..n}"),
        (
            "wider",
            "BSeq(S, n) == UNION {[1..k -> S] : k \\in 0..(n + 1)}",
        ),
        (
            "bound_range",
            "BSeq(S, n) == UNION {[1..n -> S] : k \\in 0..n}",
        ),
        ("not_a_union", "BSeq(S, n) == {[1..k -> S] : k \\in 0..n}"),
        (
            "two_bounds",
            "BSeq(S, n) == UNION {[1..k -> S] : k \\in 0..n, j \\in 0..1}",
        ),
        ("subset", "BSeq(S, n) == UNION {SUBSET S : k \\in 0..n}"),
        (
            "tuple",
            "BSeq(S, n) == UNION {[1..k -> S] : <<k, j>> \\in (0..n) \\X (0..1)}",
        ),
    ];
    for (case, bseq) in others {
        let found = refusals(case, bseq, "2");
        assert!(found.contains(&Refusal::RedefinedBSeq), "{case}: {found:?}");
    }
}

#[test]
fn a_capacity_is_a_constant_built_from_integers_constants_and_definitions() {
    for (case, cap) in [
        ("constant", "C"),
        ("definition", "Cap"),
        ("sum", "Cap + C - 1"),
    ] {
        assert_eq!(refusals(case, CANONICAL, cap), vec![], "{case}");
    }
    let refused = |cap: &str| Refusal::SeqCapacity(cap.to_owned());
    assert_eq!(
        refusals("let", CANONICAL, "CapLet"),
        vec![refused("CapLet")]
    );
    let choose = "CHOOSE x \\in 0..2 : TRUE";
    assert_eq!(refusals("choose", CANONICAL, choose), vec![refused(choose)]);
}
