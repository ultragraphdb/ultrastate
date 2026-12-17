// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{OracleError, Value};

use crate::utils_tests::synod_values::{Priest, event, ints, quiet, same, send, synod_oracle};

/// Priest 0 after `TryNewBallot(0)`.
fn trying() -> Priest {
    Priest {
        last_tried: 0,
        status: "trying",
        ..Priest::initial(0)
    }
}

#[test]
fn init_node_is_the_initial_priest() {
    let oracle = synod_oracle();
    for p in 0..3 {
        let value = oracle.init_node(&Value::Int(p)).unwrap();
        assert!(same(&value, &Priest::initial(p).value()), "{value}");
    }
    let nodes = oracle.init_nodes("Priest").unwrap();
    assert_eq!(nodes.len(), 3);
    for (p, (id, node)) in nodes.iter().enumerate() {
        assert!(same(id, &Value::Int(i32::try_from(p).unwrap())));
        assert!(same(node, &Priest::initial(id.as_int().unwrap()).value()));
    }
}

#[test]
fn a_ballot_its_owner_tries_changes_the_priest() {
    let result = synod_oracle()
        .step(
            &Priest::initial(0).value(),
            &event("TryNewBallot", &[("b", 0)]),
        )
        .unwrap();
    assert!(same(&result, &quiet(&trying())), "{result}");
}

#[test]
fn a_ballot_another_priest_owns_changes_nothing() {
    let initial = Priest::initial(2);
    let result = synod_oracle()
        .step(&initial.value(), &event("TryNewBallot", &[("b", 0)]))
        .unwrap();
    assert!(same(&result, &quiet(&initial)), "{result}");
}

#[test]
fn a_trying_priest_sends_next_ballot() {
    let result = synod_oracle()
        .step(&trying().value(), &event("SendNextBallot", &[("to", 2)]))
        .unwrap();
    let message = event("NextBallot", &[("to", 2), ("b", 0)]);
    assert!(same(&result, &send(&trying(), message)), "{result}");
}

#[test]
fn a_promise_is_answered_with_the_last_vote() {
    let oracle = synod_oracle();
    let promised = Priest {
        next_bal: 1,
        ..Priest::initial(2)
    };
    let next_ballot = event("NextBallot", &[("to", 2), ("b", 1)]);
    let promise = oracle
        .step(&Priest::initial(2).value(), &next_ballot)
        .unwrap();
    assert!(same(&promise, &quiet(&promised)), "{promise}");
    let result = oracle
        .step(&promised.value(), &event("SendLastVote", &[]))
        .unwrap();
    let last_vote = event(
        "LastVote",
        &[("to", 1), ("b", 1), ("pst", 2), ("vbal", -1), ("vdec", -1)],
    );
    assert!(same(&result, &send(&promised, last_vote)), "{result}");
}

#[test]
fn polling_takes_the_decree_of_the_greatest_reported_vote() {
    let reported = Priest {
        prev_votes: [(true, -1, -1), (true, 0, 1), (false, -1, -1)],
        ..trying()
    };
    let result = synod_oracle()
        .step(
            &reported.value(),
            &synod_oracle().record(vec![
                ("tag", Value::str("StartPolling")),
                ("q", ints(&[0, 1])),
                ("d", Value::Int(0)),
            ]),
        )
        .unwrap();
    let polling = Priest {
        status: "polling",
        quorum: vec![0, 1],
        decree: 1,
        ..reported
    };
    assert!(same(&result, &quiet(&polling)), "{result}");
}

#[test]
pub fn an_event_outside_event_is_refused() {
    let oracle = synod_oracle();
    let node = Priest::initial(0).value();
    // Step would evaluate on this one: 7 > -1 and Owner(7) = 1.
    for outside in [event("TryNewBallot", &[("b", 7)]), event("Bogus", &[])] {
        let error = oracle.step(&node, &outside).unwrap_err();
        assert_eq!(
            error,
            OracleError::Outside {
                set: "Event".to_owned(),
                value: outside.to_string()
            }
        );
    }
}

#[test]
pub fn a_node_outside_node_is_refused() {
    let node = Priest {
        me: 5,
        ..Priest::initial(0)
    };
    let error = synod_oracle()
        .step(&node.value(), &event("Forget", &[]))
        .unwrap_err();
    assert!(
        matches!(&error, OracleError::Outside { set, .. } if set == "Node"),
        "{error}"
    );
}

#[test]
fn an_event_that_cannot_be_compared_with_event_is_an_error() {
    let oracle = synod_oracle();
    let event = oracle.record(vec![
        ("tag", Value::str("TryNewBallot")),
        ("b", Value::str("one")),
    ]);
    let error = oracle
        .step(&Priest::initial(0).value(), &event)
        .unwrap_err();
    let OracleError::Evaluation {
        definition,
        arguments,
        ..
    } = &error
    else {
        panic!("{error}")
    };
    assert_eq!(definition, "membership in Event");
    assert_eq!(arguments, &[event.to_string()]);
}

#[test]
fn an_operator_applies_by_name() {
    let oracle = synod_oracle();
    let owner = oracle.apply("Owner", &[Value::Int(4)]).unwrap();
    assert!(same(&owner, &Value::Int(1)));
    let priests = oracle.apply("Priest", &[]).unwrap();
    assert!(same(&priests, &ints(&[0, 1, 2])));
}

#[test]
fn an_operator_that_cannot_be_applied_is_refused() {
    let oracle = synod_oracle();
    assert_eq!(
        oracle.apply("Nothing", &[]).unwrap_err(),
        OracleError::Missing("Nothing".to_owned())
    );
    assert_eq!(
        oracle.apply("Step", &[Value::Int(1)]).unwrap_err(),
        OracleError::Arity {
            definition: "Step".to_owned(),
            expected: 2,
            found: 1
        }
    );
    let error = oracle.apply("Cardinality", &[ints(&[1])]).unwrap_err();
    assert_eq!(
        error,
        OracleError::NotApplicable {
            definition: "Cardinality".to_owned(),
            reason: "it is a definition of a standard module".to_owned()
        }
    );
}

#[test]
fn an_operator_that_fails_names_itself_and_its_arguments() {
    let error = synod_oracle()
        .apply("Owner", &[Value::str("b")])
        .unwrap_err();
    let OracleError::Evaluation {
        definition,
        arguments,
        message,
    } = &error
    else {
        panic!("{error}")
    };
    assert_eq!(definition, "Owner");
    assert_eq!(arguments, &["\"b\"".to_owned()]);
    assert!(message.contains("SynodPriest"), "{message}");
}

#[test]
fn init_nodes_needs_a_set() {
    let error = synod_oracle().init_nodes("NoBallot").unwrap_err();
    assert!(matches!(error, OracleError::Value(_)), "{error}");
    assert_eq!(
        synod_oracle().init_nodes("Owner").unwrap_err(),
        OracleError::Arity {
            definition: "Owner".to_owned(),
            expected: 1,
            found: 0
        }
    );
}

#[test]
fn elements_are_the_values_of_a_set_definition() {
    let oracle = synod_oracle();
    let statuses = oracle.elements("Status").unwrap();
    assert_eq!(statuses.len(), 3);
    assert!(statuses.iter().any(|s| same(s, &Value::str("polling"))));
    assert_eq!(oracle.elements("Message").unwrap().len(), 204);
    let error = oracle.elements("NoBallot").unwrap_err();
    assert!(matches!(error, OracleError::Value(_)), "{error}");
    assert_eq!(
        oracle.elements("Nothing").unwrap_err(),
        OracleError::Missing("Nothing".to_owned())
    );
}
