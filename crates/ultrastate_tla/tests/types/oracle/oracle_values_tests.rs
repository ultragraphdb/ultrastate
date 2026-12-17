// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{OracleError, Value};

use crate::utils_tests::synod_values::{Priest, same, synod_oracle};

#[test]
fn a_record_equals_one_written_in_another_order() {
    let oracle = synod_oracle();
    let written = Priest::initial(1).value();
    let reversed = oracle.record(vec![
        ("decree", Value::Int(-1)),
        ("voters", oracle.set(Vec::new()).unwrap()),
        ("quorum", oracle.set(Vec::new()).unwrap()),
        (
            "prevVotes",
            oracle
                .apply("InitNode", &[Value::Int(1)])
                .unwrap()
                .apply(&Value::str("prevVotes"))
                .unwrap(),
        ),
        ("status", Value::str("idle")),
        ("nextBal", Value::Int(-1)),
        ("prevDec", Value::Int(-1)),
        ("prevBal", Value::Int(-1)),
        ("lastTried", Value::Int(-1)),
        ("outcome", Value::Int(-1)),
        ("me", Value::Int(1)),
    ]);
    assert!(same(&written, &reversed));
    let evaluated = oracle.init_node(&Value::Int(1)).unwrap();
    assert!(same(&evaluated, &reversed));
}

#[test]
fn a_set_ignores_order_and_repeats() {
    let oracle = synod_oracle();
    let set = oracle
        .set(vec![Value::Int(2), Value::Int(0), Value::Int(2)])
        .unwrap();
    assert_eq!(set.to_string(), "{0, 2}");
}

#[test]
fn a_function_over_one_to_n_is_a_tuple() {
    let oracle = synod_oracle();
    let pairs = vec![
        (Value::Int(2), Value::Bool(false)),
        (Value::Int(1), Value::Bool(true)),
    ];
    let function = oracle.function(pairs).unwrap();
    assert!(same(
        &function,
        &Value::tuple(vec![Value::Bool(true), Value::Bool(false)])
    ));
    let keys = vec![
        (Value::Int(1), Value::Int(0)),
        (Value::str("a"), Value::Int(0)),
    ];
    assert!(matches!(oracle.function(keys), Err(OracleError::Value(_))));
}

#[test]
fn a_string_is_the_string_of_its_text_however_often_it_is_asked_for() {
    let oracle = synod_oracle();
    for _ in 0..3 {
        for text in ["idle", "idl", "idle_", ""] {
            assert!(same(&oracle.string(text), &Value::str(text)), "{text}");
        }
    }
    // Two slices at one address differ by their length.
    let text = "lastTried";
    assert_eq!(oracle.string(&text[..4]).to_string(), "\"last\"");
    assert_eq!(oracle.string(text).to_string(), "\"lastTried\"");
}

#[test]
pub fn values_tla_rs_cannot_compare_are_unequal() {
    let oracle = synod_oracle();
    assert!(oracle.equal(&Value::Int(1), &Value::Int(1)));
    assert!(!oracle.equal(&Value::Int(1), &Value::Int(2)));
    assert!(!oracle.equal(&Value::Int(1), &Value::str("a")));
}
