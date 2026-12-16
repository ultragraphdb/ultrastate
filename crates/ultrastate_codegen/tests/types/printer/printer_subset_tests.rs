// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The sets a step builds: which elements `Set` is wide enough for, and where a bitset struct
//! that leaves out an element outside its type's is refused.

use std::path::PathBuf;
use std::process::Output;

use crate::utils_tests::{assert_code_contains, fixture, run_gen, spec_scratch, stderr};

/// A node whose arm `Go` is `{body}`, with the definitions `{defs}`, and whose integers reach 20.
const NODE: &str = "---- MODULE Sets ----
EXTENDS Integers, FiniteSets, Sequences, BoundedSeq
Val == 0..2
Message == [tag : {\"Ping\"}, v : Val]
Node == [acc : SUBSET Val, h : SUBSET (Val \\X Val), m : SUBSET Message, n : 0..20,
         log : BSeq(SUBSET Val, 1), f : [0..1 -> SUBSET Val]]
Event == [tag : {\"Go\"}, k : Val] \\cup Message
InitNode(p) == [acc |-> {}, h |-> {}, m |-> {}, n |-> 0, log |-> <<>>, f |-> [i \\in 0..1 |-> {}]]
Quiet(s) == [node |-> s, out |-> <<>>]
Flag(s, b) == Quiet([s EXCEPT !.n = IF b THEN 1 ELSE 2])
Out(t) == {<<x, x + 1>> : x \\in t}
Inc(t) == {y + 1 : y \\in t}
OfAcc(r) == Inc(r.acc)
OfQ(r) == Inc(r.q)
Node1(t) == [acc |-> t, h |-> {}, m |-> {}, n |-> 0, log |-> <<>>, f |-> [i \\in 0..1 |-> {}]]
{defs}
Step(s, e) ==
  CASE e.tag = \"Go\" -> {body}
    [] e.tag = \"Ping\" -> [node |-> s, out |-> <<[tag |-> \"Ping\", v |-> 0]>>]
====
";

/// The output of `gen` on the node of `body` and `defs`, the folder it wrote, and the module.
fn generate(case: &str, body: &str, defs: &str) -> (Output, PathBuf, String) {
    let (spec, out) = spec_scratch(&format!("subset_{case}"), &fixture("nodes"));
    let module = NODE.replace("{body}", body).replace("{defs}", defs);
    std::fs::write(spec.join("Sets.tla"), &module).unwrap();
    std::fs::write(spec.join("Sets.cfg"), "").unwrap();
    let output = run_gen(&[
        "--skip_obligations",
        "--folder_out_name=sets",
        spec.to_str().unwrap(),
        spec.join("Sets.cfg").to_str().unwrap(),
        out.to_str().unwrap(),
    ]);
    (output, out.join("sets/src/lib.rs"), module)
}

/// The code generated for the arm `body`.
fn code(case: &str, body: &str, defs: &str) -> String {
    let (output, lib, _) = generate(case, body, defs);
    assert!(output.status.success(), "{case}: {}", stderr(&output));
    std::fs::read_to_string(lib).unwrap()
}

/// `text` with each doc comment on one line.
fn unwrapped(text: &str) -> String {
    text.replace("\n    /// ", " ")
}

/// Asserts that `gen` refuses `body`, where it writes `at` last, saying `what`.
fn refuses(case: &str, body: &str, at: &str, what: &str) {
    let (output, _, module) = generate(case, body, "");
    let offset = module.find(body).unwrap() + body.rfind(at).unwrap();
    let before = module.get(..offset).unwrap();
    let line = before.matches('\n').count() + 1;
    let column = before.rsplit('\n').next().unwrap().chars().count() + 1;
    let expected = format!("Sets.tla:{line}:{column}: not translated: {what}");
    let printed = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{case}: {printed}");
    assert!(
        printed.contains(&expected),
        "{case}: {expected}\nin {printed}"
    );
}

/// Pairs the second of which may lie outside `Val`.
const PAIRS: &str = "{<<x, x + 1>> : x \\in s.acc}";

/// The refusal of `use_of` a bitset that may lack an element.
fn lacks(use_of: &str) -> String {
    format!(
        "{use_of} a set built of elements that may lie outside its type's: a bitset leaves them \
         out, which only a set stored or sent allows"
    )
}

#[test]
fn each_operation_refuses_a_bitset_that_may_lack_an_element() {
    let (operation, compared) = ("a set operation on", "a comparison of");
    for (case, body, at, use_of) in [
        ("equal", format!("Flag(s, s.h = {PAIRS})"), PAIRS, compared),
        (
            "left",
            format!("Flag(s, (s.h \\cup {PAIRS}) = s.h)"),
            "s.h \\cup",
            compared,
        ),
        (
            "differs",
            format!("Flag(s, s.h # {PAIRS})"),
            PAIRS,
            compared,
        ),
        (
            "literal",
            "Flag(s, s.h = {<<e.k, e.k + 1>>})".to_owned(),
            "{<<",
            compared,
        ),
        (
            "within",
            format!("Flag(s, s.h \\subseteq {PAIRS})"),
            PAIRS,
            operation,
        ),
        (
            "contains",
            format!("Flag(s, (s.h \\cup {PAIRS}) \\subseteq s.h)"),
            "s.h \\cup",
            operation,
        ),
        (
            "cap",
            format!("Quiet([s EXCEPT !.h = s.h \\cap {PAIRS}])"),
            PAIRS,
            operation,
        ),
        (
            "minus",
            format!("Quiet([s EXCEPT !.h = s.h \\ {PAIRS}])"),
            PAIRS,
            operation,
        ),
        (
            "member",
            format!("Flag(s, <<1, 2>> \\in (s.h \\cup {PAIRS}))"),
            "s.h \\cup",
            "membership in",
        ),
        (
            "member_message",
            "Flag(s, [tag |-> \"Ping\", v |-> 0] \\notin \
             (s.m \\cup {[tag |-> \"Ping\", v |-> e.k + 1]}))"
                .to_owned(),
            "s.m \\cup",
            "membership in",
        ),
        (
            "size",
            format!("Quiet([s EXCEPT !.n = Cardinality(s.h \\cup {PAIRS})])"),
            "s.h",
            "Cardinality of",
        ),
    ] {
        refuses(case, &body, at, &lacks(use_of));
    }
}

#[test]
fn a_bitset_that_may_lack_an_element_is_followed_through_what_holds_it() {
    for (case, body, at) in [
        (
            "if",
            format!("Flag(s, (IF e.k = 0 THEN s.h ELSE {PAIRS}) = s.h)"),
            "IF",
        ),
        ("let", format!("LET t == {PAIRS} IN Flag(s, s.h = t)"), "t)"),
        ("operator", "Flag(s, s.h = Out(s.acc))".to_owned(), "Out"),
        (
            "field",
            format!("LET t == [s EXCEPT !.h = {PAIRS}] IN Flag(s, t.h = s.h)"),
            "t.h",
        ),
        (
            "record",
            format!("LET t == [s EXCEPT !.h = {PAIRS}] IN Flag(s, s = t)"),
            "t)",
        ),
        (
            "message",
            "Flag(s, s.m = {[tag |-> \"Ping\", v |-> e.k + 1]})".to_owned(),
            "{[",
        ),
    ] {
        refuses(case, &body, at, &lacks("a comparison of"));
    }
}

#[test]
fn a_bitset_whose_elements_lie_in_its_type_is_compared() {
    let text = code(
        "inside",
        "Flag(s, s.h = {<<x, e.k>> : x \\in s.acc} /\\ <<e.k, e.k + 1>> \\notin s.h \
         /\\ s.m = {[tag |-> \"Ping\", v |-> e.k]})",
        "",
    );
    let at = text.find("fn with(self, x: (i32, i32))").unwrap();
    let with = text.get(at..).unwrap().split("\n    }").next().unwrap();
    assert!(with.contains("debug_assert!(i.is_some()"), "{with}");
    assert!(
        unwrapped(&text).contains("their types place those the step adds in it"),
        "{text}"
    );
    assert!(!text.contains("or `self` when `x` lies outside"), "{text}");
}

#[test]
fn a_bitset_stored_may_take_an_element_outside_its_type_without_an_assertion() {
    let text = code(
        "stored",
        "Quiet([s EXCEPT !.h = @ \\cup {<<e.k, e.k + 1>>} \\cup Out(s.acc)])",
        "",
    );
    let at = text.find("fn with(self, x: (i32, i32))").unwrap();
    let with = text.get(at..).unwrap().split("\n    }").next().unwrap();
    assert!(!with.contains("debug_assert!"), "{with}");
    assert!(
        unwrapped(&text).contains("or `self` when `x` lies outside the set's domain"),
        "{text}"
    );
    assert_code_contains(
        &text,
        "bits(t).fold(ValValSet::EMPTY, |acc, x| acc.with((x, x + 1)))",
    );
}

#[test]
fn a_set_map_is_refused_outside_0_to_63_and_widens_set() {
    for (case, map, values) in [
        ("below", "{x - 1 : x \\in s.acc}", "-1..=1"),
        ("above", "{x + 62 : x \\in s.acc}", "62..=64"),
    ] {
        let what =
            format!("a set that may hold values in {values}, outside the 0..64 a bitset holds");
        let body = format!("Flag(s, 1 \\in {map})");
        let at = map.get(1..map.find(" :").unwrap()).unwrap();
        refuses(case, &body, at, &what);
    }
    for (case, map, set) in [
        ("narrow", "{x + 5 : x \\in s.acc}", "u8"),
        ("wide", "{x + 6 : x \\in s.acc}", "u16"),
        ("widest", "{x + 61 : x \\in s.acc}", "u64"),
    ] {
        let text = code(case, &format!("Flag(s, 1 \\in {map})"), "");
        assert_code_contains(&text, &format!("pub type Set = {set};"));
    }
}

/// `Near` is first printed for the model's integers, 0 to 20, whose set `{i + 9}` needs 30 bits
/// and where `i - 1` leaves a bitset's values; then for its argument's, 1 to 3, where `Set`
/// needs no more than sixteen.
#[test]
fn an_attempt_that_fails_leaves_no_wider_set() {
    let text = code(
        "retry",
        "Flag(s, 1 \\in Near(e.k + 1))",
        "Near(i) == {i + 9} \\cup {i - 1}",
    );
    assert_code_contains(&text, "pub type Set = u16;");
}

#[test]
fn a_bound_in_parentheses_names_its_variable() {
    let text = code(
        "parentheses",
        "Flag(s, \\E low \\in ( (s.acc) \\cup {1}) : low \\in {high \\in (s.acc) : high > 0})",
        "",
    );
    for part in [
        "bits(s.acc | bit(1)).any(|low|",
        "bits(s.acc).filter(|&high| high > 0)",
    ] {
        assert_code_contains(&text, part);
    }
}

#[test]
fn a_replaced_bseq_is_refused_where_the_node_applies_it() {
    let (spec, out) = spec_scratch("replaced_bseq", &fixture("nodes"));
    let module = "---- MODULE Bound ----\nEXTENDS Integers, BoundedSeq\n\
                  Node == [q : BSeq(0..1, 2)]\nMessage == [tag : {\"M\"}]\nEvent == Message\n\
                  InitNode(p) == [q |-> <<>>]\n\
                  Step(s, e) == CASE e.tag = \"M\" -> [node |-> s, out |-> <<>>]\n\
                  Longer(S, n) == UNION {[1..k -> S] : k \\in 0..(n + 1)}\n====\n";
    std::fs::write(spec.join("Bound.tla"), module).unwrap();
    std::fs::write(spec.join("Bound.cfg"), "CONSTANT BSeq <- Longer\n").unwrap();
    let output = run_gen(&[
        "--skip_obligations",
        "--folder_out_name=bound",
        spec.to_str().unwrap(),
        spec.join("Bound.cfg").to_str().unwrap(),
        out.to_str().unwrap(),
    ]);
    let refusal = "Bound.tla:3:14: BSeq, which the configuration replaces: BSeq <- Longer";
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains(refusal), "{}", stderr(&output));
}

/// Each arm alone adds 1 to a set that reaches 7: whatever holds that set in between, and
/// whichever narrower set is met first, `Set` holds 8.
#[test]
fn set_is_wide_enough_for_every_set_a_step_builds() {
    let high = "{x + 5 : x \\in s.acc}";
    for (case, body) in [
        ("union", format!("8 \\in Inc(s.acc \\cup {high})")),
        (
            "written",
            "LET t == s.acc \\cup {e.k + 5} IN 8 \\in Inc(t)".to_owned(),
        ),
        ("order", format!("1 \\in Inc(s.acc) \\/ 8 \\in Inc({high})")),
        (
            "except",
            format!("1 \\in OfAcc(s) \\/ 8 \\in OfAcc([s EXCEPT !.acc = {high}])"),
        ),
        (
            "node",
            format!("1 \\in OfAcc(Node1(s.acc)) \\/ 8 \\in OfAcc(Node1({high}))"),
        ),
        (
            "node_again",
            format!("1 \\in OfAcc(s) \\/ 7 \\in Node1({high}).acc \\/ 8 \\in OfAcc(Node1({high}))"),
        ),
        (
            "record_again",
            format!(
                "1 \\in OfQ([q |-> s.acc, z |-> 1]) \\/ 7 \\in [q |-> {high}, z |-> 2].q \\/ \
                 8 \\in OfQ([q |-> {high}, z |-> 2])"
            ),
        ),
        (
            "sequence",
            format!("LET t == [s EXCEPT !.log = <<{high}>>] IN 8 \\in Inc(t.log[1])"),
        ),
        (
            "append",
            format!("LET t == [s EXCEPT !.log = Append(@, {high})] IN 8 \\in Inc(Head(t.log))"),
        ),
        (
            "entry",
            format!("LET t == [s EXCEPT !.f[0] = {high}] IN 8 \\in Inc(t.f[0])"),
        ),
        (
            "function",
            "LET g == [i \\in 0..1 |-> {x + 4 + i : x \\in s.acc}] IN 8 \\in Inc(g[1])".to_owned(),
        ),
        (
            "closure",
            format!("LET g(t) == {{y + 1 : y \\in t}} IN 1 \\in g(s.acc) \\/ 8 \\in g({high})"),
        ),
        (
            "branch",
            format!("8 \\in Inc(IF e.k = 0 THEN s.acc ELSE {high})"),
        ),
        ("cap", format!("8 \\in Inc({high} \\cap {high})")),
        ("minus", format!("8 \\in Inc({high} \\ s.acc)")),
        ("filter", format!("8 \\in Inc({{y \\in {high} : y > 5}})")),
        ("empty", format!("1 \\in Inc({{}}) \\/ 8 \\in Inc({high})")),
    ] {
        let text = code(&format!("width_{case}"), &format!("Flag(s, {body})"), "");
        assert!(text.contains("pub type Set = u16;"), "{case}: {text}");
    }
}
