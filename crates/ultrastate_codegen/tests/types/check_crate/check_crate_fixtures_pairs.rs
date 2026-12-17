// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The fixture check crates on the pairs the obligations admit, and their inverses of α.

use super::check_workspace::{line, number};
use super::{assert_code_contains, counts, report, workspace};

/// Each fixture's pairs the obligations admit: those of the joint checks, as many again with
/// the fields not read at other values, and two for each of the 20,000 random nodes per arm with
/// an event. `wide`'s Shout reads both fields of the node, so its 9 pairs leave none to vary.
#[test]
fn every_pair_the_fixture_obligations_admit_agrees_with_step() {
    for (name, exact, refilled, arms) in [
        ("tiny", 29, 29, 5),
        ("wide", 39, 30, 3),
        ("mixed", 22, 22, 5),
    ] {
        let (printed, code) = report(name, &["obligation_steps", "--threads=3"]);
        assert_eq!(code, Some(0), "{printed}");
        assert_eq!(line(&printed, "verdict"), "pass");
        assert!(!printed.contains("failure:"), "{printed}");
        assert!(!printed.contains("states:"), "{printed}");
        let admitted = exact + refilled + arms * 40_000;
        assert_eq!(number(&printed, "pairs exact"), exact);
        assert_eq!(number(&printed, "pairs refilled"), refilled);
        assert_eq!(number(&printed, "pairs of every class"), 0);
        assert_eq!(number(&printed, "pairs sampled"), arms * 40_000);
        assert_eq!(number(&printed, "pairs represented"), 0);
        for key in ["pairs admitted", "pairs checked", "pairs agreeing"] {
            assert_eq!(number(&printed, key), admitted, "{key} in\n{printed}");
        }
    }
}

#[test]
fn a_bug_in_the_generated_step_fails_the_obligations_pairs_naming_both_results() {
    let (printed, code) = report("tinybug", &["obligation_steps", "--threads=1"]);
    assert_eq!(code, Some(1), "{printed}");
    assert_eq!(line(&printed, "verdict"), "fail");
    // The bug reads `acked`, which Step's Bump does not.
    let reads = "the arm Bump of step reads acked, and that of Step does not";
    assert_eq!(line(&printed, "failure"), reads);
    for part in [
        "failure: step and Step disagree\n",
        "  arm: Bump (exact)\n  node: Node { me: 0, v: 0, acked: false }",
        "  event: Bump\n",
        "  generated: [node |-> [v |-> 1, acked |-> TRUE, me |-> 0], out |-> <<>>]",
        "  tla-rs: [node |-> [v |-> 1, acked |-> FALSE, me |-> 0], out |-> <<>>]",
        "failure: 1 pairs checked of the 40004 the obligations admit",
    ] {
        assert!(printed.contains(part), "{part} in\n{printed}");
    }
    // On one thread the first pair, at the count 0, fails and ends the run.
    assert_eq!(number(&printed, "pairs agreeing"), 0);
}

/// A decoder that is not α's inverse fails on the first pair it decodes wrongly. `tinyalpha`'s
/// α of `me` is wrong only where `me` is not 0: Bump's exact pairs leave `me` at 0, the pairs
/// with the unread fields at other values do not.
#[test]
fn a_decoder_that_is_not_the_inverse_of_alpha_fails_the_obligations_pairs() {
    for (name, arm, decoded) in [
        (
            "tinydecode",
            "Push (exact)",
            "decoded: Push { to: 1, from: 1, v: 0 }",
        ),
        (
            "tinyalpha",
            "Bump (refilled)",
            "decoded: Node { me: 1, v: 0, acked: true }",
        ),
    ] {
        let (printed, code) = report(name, &["obligation_steps", "--threads=1"]);
        assert_eq!(code, Some(1), "{printed}");
        assert_eq!(line(&printed, "failure"), "decode is not the inverse of α");
        for part in [decoded, &format!("  arm: {arm}"), "pairs checked of the"] {
            assert!(printed.contains(part), "{part} in\n{printed}");
        }
    }
}

#[test]
fn a_decoder_that_is_not_the_inverse_of_alpha_fails_alpha_naming_the_value() {
    let (printed, code) = report("tinydecode", &["alpha"]);
    // The 4 pushes whose `to` and `from` differ do not decode back.
    assert_eq!(code, Some(1), "{printed}");
    assert_eq!(
        counts(&printed, "Event"),
        "values 14, expected 14, distinct 14, in type 14, decoded 10"
    );
    let failure = "failure: decoding α of the Event Push { to: 0, from: 1, v: 0 } gives Ok(Push \
                   { to: 0, from: 0, v: 0 })";
    assert!(printed.contains(failure), "{printed}");
    assert_eq!(printed.matches("failure:").count(), 1, "{printed}");
}

#[test]
fn a_decoder_root_holds_only_the_helpers_its_types_call() {
    let root = std::fs::read_to_string(workspace().join("tiny_check/src/decode/mod.rs")).unwrap();
    // tiny's types hold no enum of strings.
    assert!(!root.contains("\nfn string("), "{root}");
    for helper in ["record", "tag", "items", "tuple", "elements"] {
        assert!(
            root.contains(&format!("\nfn {helper}")),
            "{helper} in\n{root}"
        );
    }
}

/// Raise's 1,100,000 values of `votes` and events are more than a joint check lists. Each value
/// is compared with each of the 110 events, the fields not read at two values.
#[test]
fn an_abstracted_arm_is_compared_on_every_value_of_the_fields_it_reads() {
    let (printed, code) = report("class", &["obligation_steps"]);
    assert_eq!(code, Some(0), "{printed}");
    assert_eq!(number(&printed, "pairs of every class"), 2 * 10_000 * 110);
    assert_eq!(line(&printed, "reads Raise"), "votes");
    let (wrong, code_of_wrong) = report("classbug", &["obligation_steps"]);
    assert_eq!(code_of_wrong, Some(1), "{wrong}");
    assert_eq!(
        number(&wrong, "pairs agreeing"),
        number(&wrong, "pairs admitted")
    );
    for part in [
        "failure: step and Step disagree\n",
        "votes: [3, 1, 4, 1]",
        "event: Raise { d: 73 }",
        "tla-rs, but for the fields kept: ",
    ] {
        assert!(wrong.contains(part), "{part} in\n{wrong}");
    }
}

#[test]
fn a_step_that_may_read_more_than_step_of_the_specification_fails() {
    for (name, failure) in [
        (
            "tinyread",
            "the arm Bump of step reads me, and that of Step does not",
        ),
        (
            "tinywhole",
            "the arm Bump of step may read every field: an expression is not followed",
        ),
        ("tinyfield", "the field me of Node is [] in the core"),
        ("tinyhidden", "the fields of NodeOut are not those α reads"),
    ] {
        let (printed, code) = report(name, &["obligation_steps"]);
        assert_eq!(code, Some(1), "{printed}");
        assert_eq!(line(&printed, "failure"), failure);
        assert_eq!(
            number(&printed, "pairs agreeing"),
            number(&printed, "pairs admitted")
        );
    }
}

#[test]
fn a_difference_that_alpha_does_not_show_fails_alpha_and_the_obligations_pairs() {
    let (start, code_of_start) = report("richrest", &["alpha"]);
    assert_eq!(code_of_start, Some(1), "{start}");
    let hidden = "init_node(0) is not what InitNode(0) decodes to\n  node: Node { ";
    assert!(start.contains(hidden), "{start}");
    let (printed, code) = report("richrest", &["obligation_steps"]);
    assert_eq!(code, Some(1), "{printed}");
    for part in [
        "failure: step and Step disagree\n  arm: Grow ",
        "\n  α hides the difference: NodeOut { ",
        "\n    is not NodeOut { ",
    ] {
        assert!(printed.contains(part), "{part} in\n{printed}");
    }
}

/// The text of the generated file `path` of the fixture crate `name`.
fn source(name: &str, path: &str) -> String {
    std::fs::read_to_string(workspace().join(name).join("src").join(path)).unwrap()
}

/// tiny's node takes three bytes, so `clippy::trivially_copy_pass_by_ref` asks for it by value.
#[test]
fn a_small_node_is_passed_by_value() {
    assert_code_contains(
        &source("tiny_check", "utils/node_fields.rs"),
        "fn same_field(a: Node, b: Node, field: usize)",
    );
    assert_code_contains(
        &source("tiny_check", "types/step_reads/mod.rs"),
        "!same_field(a, b, field)",
    );
    assert_code_contains(
        &source(
            "tiny_check",
            "types/obligation_steps/obligation_steps_classes.rs",
        ),
        "same_field(generated.node(), from, field)",
    );
}

/// rich's node takes at least ten bytes.
#[test]
fn a_large_node_is_passed_by_reference() {
    assert_code_contains(
        &source("rich_check", "utils/node_fields.rs"),
        "fn same_field(a: &Node, b: &Node, field: usize)",
    );
    assert_code_contains(
        &source("rich_check", "types/step_reads/mod.rs"),
        "!same_field(&a, &b, field)",
    );
    assert_code_contains(
        &source(
            "rich_check",
            "types/obligation_steps/obligation_steps_classes.rs",
        ),
        "same_field(&generated.node(), &from, field)",
    );
}
