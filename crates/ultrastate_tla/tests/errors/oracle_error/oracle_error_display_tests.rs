// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::error::Error;

use ultrastate_tla::OracleError;

#[test]
fn each_error_names_the_definition_and_the_values() {
    let cases = [
        (
            OracleError::Missing("Init".to_owned()),
            "the model does not define Init",
        ),
        (
            OracleError::NotApplicable {
                definition: "F".to_owned(),
                reason: "it is a function definition".to_owned(),
            },
            "F cannot be applied to values: it is a function definition",
        ),
        (
            OracleError::Arity {
                definition: "Step".to_owned(),
                expected: 2,
                found: 1,
            },
            "Step takes 2 arguments and was given 1",
        ),
        (
            OracleError::Evaluation {
                definition: "Step".to_owned(),
                arguments: vec!["1".to_owned(), "\"e\"".to_owned()],
                message: "no CASE arm".to_owned(),
            },
            "Step does not evaluate on 1, \"e\": no CASE arm",
        ),
        (
            OracleError::Evaluation {
                definition: "Init".to_owned(),
                arguments: Vec::new(),
                message: "x is unassigned".to_owned(),
            },
            "Init does not evaluate: x is unassigned",
        ),
        (
            OracleError::Outside {
                set: "Event".to_owned(),
                value: "[tag |-> \"Bogus\"]".to_owned(),
            },
            "[tag |-> \"Bogus\"] is not in Event",
        ),
        (
            OracleError::StateWidth {
                expected: 3,
                found: 2,
            },
            "a state of 2 values, where the model has 3 variables",
        ),
        (
            OracleError::Value("cannot sort".to_owned()),
            "the value cannot be built: cannot sort",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
        assert!(error.source().is_none());
    }
}
