// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use crate::utils_tests::{Case, cell_property, cell_refused};

#[test]
fn test_case_with_other_is_a_chain_of_conditions() {
    let added =
        r"CaseO == (CASE nodes[0].term = 0 -> 1 [] nodes[0].term = 1 -> 2 [] OTHER -> 3) = last[0]";
    let expected = r"Definition CaseO (st : State) : Prop :=
  (if term (nodes st 0) =? 0 then 1 else if term (nodes st 0) =? 1 then 2 else 3) = last st 0.";
    assert_eq!(cell_property("case_other", added, "CaseO"), expected);
}

#[test]
fn test_case_without_other_is_refused() {
    let added = r"CaseN == (CASE nodes[0].term = 0 -> 1 [] nodes[0].term = 1 -> 2) = last[0]";
    let what = cell_refused("case_no_other", added, "CaseN", "CaseN ==");
    assert_eq!(
        what,
        "a CASE without OTHER, whose value is unknown where no guard holds"
    );
}

#[test]
fn test_case_without_other_whose_guard_holds_is_its_arm() {
    let added = r"CaseT == (CASE 1 > 2 -> 1 [] TRUE -> nodes[0].term) = last[0]";
    let expected = r"Definition CaseT (st : State) : Prop := (if 2 <? 1 then 1 else term (nodes st 0)) = last st 0.";
    assert_eq!(cell_property("case_true", added, "CaseT"), expected);
}

#[test]
fn test_a_tag_with_two_arms_takes_the_first() {
    let case = Case::cell("case_twice")
        .with(
            r#"[] e.tag = "Pong" -> Quiet([s EXCEPT !.seen = @ \cup {e.from}])"#,
            r#"[] e.tag = "Pong" -> Quiet([s EXCEPT !.seen = @ \cup {e.from}])
    [] e.tag = "Pong" -> Quiet(s)"#,
        )
        .adding("Zero == nodes[0].term = 0")
        .property("Zero");
    let spec = case.spec();
    assert!(
        spec.contains("  | EvPong _ e_from =>\n    Quiet\n"),
        "{spec}"
    );
}

#[test]
fn test_a_case_on_tags_without_an_arm_for_each_is_refused() {
    let case = Case::cell("case_missing_tag")
        .with(
            r#"    [] e.tag = "Pong" -> Quiet([s EXCEPT !.seen = @ \cup {e.from}])"#,
            "",
        )
        .adding("Zero == nodes[0].term = 0")
        .property("Zero");
    assert_eq!(
        case.refused_at("CASE e.tag"),
        "a CASE on a tag without an arm for each"
    );
}
