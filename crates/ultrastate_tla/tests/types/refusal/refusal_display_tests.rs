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
    ];
    for (refusal, expected) in cases {
        assert_eq!(refusal.to_string(), expected);
    }
}
