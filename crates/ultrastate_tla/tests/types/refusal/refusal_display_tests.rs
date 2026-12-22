// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::Refusal;

#[test]
fn each_refusal_names_the_construct() {
    let text = |name: &str| name.to_owned();
    let cases = [
        (
            Refusal::MissingDefinition(text("Step")),
            "TLA-core requires the definition Step",
        ),
        (
            Refusal::UnboundedDomain(text("Nat")),
            "the domain Nat has no upper bound",
        ),
        (
            Refusal::UnboundedField {
                field: text("count"),
                domain: text("Nat"),
            },
            "the field count ranges over Nat, which has no upper bound",
        ),
        (
            Refusal::UntypedVariable(text("x")),
            "the type invariant gives the variable x no finite type",
        ),
        (
            Refusal::DuplicateTag(text("Inc")),
            "two record sets carry the tag \"Inc\"",
        ),
        (
            Refusal::StateVariable(text("x")),
            "the state variable x in a node specification; its step is a pure operator",
        ),
        (Refusal::Primed, "a primed expression or UNCHANGED"),
        (Refusal::Enabled, "ENABLED"),
        (Refusal::Temporal(text("[]")), "the temporal operator []"),
        (
            Refusal::Recursion(text("Down")),
            "the definition Down reaches itself",
        ),
        (Refusal::UnboundedQuantifier, "a quantifier without a set"),
        (Refusal::UnboundedChoose, "CHOOSE without a set"),
        (
            Refusal::OperatorParameter,
            "an operator passed as an argument",
        ),
        (Refusal::UnsupportedOperator(text("G")), "the operator G"),
        (
            Refusal::ImpureOperator(text("JavaTime")),
            "the standard operator JavaTime, which is not a pure, deterministic function",
        ),
        (
            Refusal::UnsupportedType(text("X")),
            "no TLA-core type for X",
        ),
        (
            Refusal::RedefinedBSeq,
            "a BSeq other than BoundedSeq's BSeq(S, n) == UNION {[1..k -> S] : k \\in 0..n}",
        ),
        (
            Refusal::SeqCapacity(text("Len(q)")),
            "the capacity Len(q) of BSeq, which is not a constant non-negative integer",
        ),
        (
            Refusal::ClusterShape(text("a history update that primes a variable")),
            "not a TLA-core cluster: a history update that primes a variable",
        ),
    ];
    for (refusal, expected) in cases {
        assert_eq!(refusal.to_string(), expected);
    }
}

#[test]
fn the_refusal_of_a_replaced_bseq_gives_the_line_of_the_configuration() {
    assert_eq!(
        Refusal::ReplacedBSeq("BSeq <- MCBSeq".to_owned()).to_string(),
        "BSeq, which the configuration replaces: BSeq <- MCBSeq; TLA-core reads BoundedSeq's only"
    );
}

#[test]
fn a_refusal_of_a_machine_names_what_differs() {
    assert_eq!(
        Refusal::MachineShape("another number of variables than one".to_owned()).to_string(),
        "not a single machine: another number of variables than one"
    );
}
