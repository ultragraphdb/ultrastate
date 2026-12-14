// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The fixture check crates on the pairs the obligations admit, and their inverses of α.

use super::check_workspace::{line, number};
use super::{counts, report, workspace};

/// Each fixture's pairs the obligations admit: those of the joint checks and two for each of
/// the 20,000 random nodes per arm with an event; the exact pairs of each arm and the arms with
/// events.
#[test]
fn every_pair_the_fixture_obligations_admit_agrees_with_step() {
    for (name, exact, arms) in [("tiny", 29, 5), ("wide", 39, 3), ("mixed", 22, 5)] {
        let (printed, code) = report(name, &["obligation_steps", "--threads=3"]);
        assert_eq!(code, Some(0), "{printed}");
        assert_eq!(line(&printed, "verdict"), "pass");
        assert!(!printed.contains("failure:"), "{printed}");
        assert!(!printed.contains("states:"), "{printed}");
        let admitted = exact + arms * 40_000;
        assert_eq!(number(&printed, "pairs exact"), exact);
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
    assert_eq!(line(&printed, "failure"), "step and Step disagree");
    for part in [
        "  arm: Bump (exact)\n  node: Node { me: 0, v: 0, acked: false }",
        "  event: Bump\n",
        "  generated: [node |-> [v |-> 1, acked |-> TRUE, me |-> 0], out |-> <<>>]",
        "  tla-rs: [node |-> [v |-> 1, acked |-> FALSE, me |-> 0], out |-> <<>>]",
        "failure: 1 pairs checked of the 40002 the obligations admit",
    ] {
        assert!(printed.contains(part), "{part} in\n{printed}");
    }
    // On one thread the first pair, at the count 0, fails and ends the run.
    assert_eq!(number(&printed, "pairs agreeing"), 0);
}

/// A decoder that is not α's inverse fails on the first pair it decodes wrongly. `tinyalpha`'s
/// α of `me` is wrong only where `me` is not 0: Bump's exact pairs leave `me` at 0, its random
/// nodes do not.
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
            "Bump (sampled)",
            "decoded: Node { me: 1, v: 1, acked: false }",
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
