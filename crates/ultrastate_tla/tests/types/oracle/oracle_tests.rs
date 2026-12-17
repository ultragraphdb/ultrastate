// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;
use std::time::Instant;

use ultrastate_tla::{Oracle, OracleError, TlaModel, Value, ValueKey};

use crate::utils_tests::process::{in_own_process, synod};
use crate::utils_tests::synod_values::{pairs, reachable, same, synod_oracle};
use crate::utils_tests::{fixture, synod_model};

/// The oracle of the fixture `oracle/name.cfg`.
fn fixture_oracle(name: &str) -> Result<Oracle, OracleError> {
    let model = TlaModel::load(&fixture(&format!("oracle/{name}.cfg"))).unwrap();
    Oracle::new(&model)
}

#[test]
fn the_oracle_is_shared_across_threads() {
    fn shared<T: Send + Sync>() {}
    shared::<Oracle>();
    shared::<ValueKey>();
    assert!(std::ptr::eq(
        synod_oracle().model().module().spec(),
        synod_model().module().spec()
    ));
}

/// Eight threads evaluate the same steps and successors and find what one thread finds.
#[test]
fn threads_agree_with_one_thread() {
    let oracle = synod_oracle();
    let states = reachable(150);
    let pairs = pairs(&states, 300);
    let steps: Vec<Value> = pairs
        .iter()
        .map(|(n, e)| oracle.step(n, e).unwrap())
        .collect();
    let successors: Vec<usize> = states
        .iter()
        .map(|s| oracle.successors(s).unwrap().len())
        .collect();
    std::thread::scope(|scope| {
        for thread in 0..8 {
            let (pairs, steps, states, successors) = (&pairs, &steps, &states, &successors);
            let _handle = scope.spawn(move || {
                for (index, (node, event)) in pairs.iter().enumerate().skip(thread) {
                    assert!(same(&oracle.step(node, event).unwrap(), &steps[index]));
                }
                for (index, state) in states.iter().enumerate().skip(thread) {
                    assert_eq!(oracle.successors(state).unwrap().len(), successors[index]);
                }
            });
        }
    });
}

#[test]
pub fn definitions_that_cannot_be_applied_are_refused() {
    let _peak_mb = in_own_process(
        module_path!(),
        "definitions_that_cannot_be_applied_are_refused",
        || {
            let oracle = fixture_oracle("OracleCases").unwrap();
            let refused = |name: &str| {
                let error = oracle.apply(name, &[]).unwrap_err();
                let OracleError::NotApplicable { reason, .. } = error else {
                    panic!("{error}")
                };
                reason
            };
            assert_eq!(refused("Squares"), "it is a function definition");
            assert_eq!(refused("Twice"), "it takes an operator parameter");
            assert_eq!(refused("Replaced"), "the configuration replaces it");
        },
    );
}

#[test]
pub fn a_counter_steps_and_fails_where_its_spec_fails() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_counter_steps_and_fails_where_its_spec_fails",
        || {
            let oracle = fixture_oracle("OracleCases").unwrap();
            let inc = Value::str("inc");
            let result = oracle.step(&Value::Int(1), &inc).unwrap();
            assert_eq!(result.to_string(), "[node |-> 2, out |-> <<>>]");
            let outside = oracle.step(&Value::Int(3), &inc).unwrap_err();
            assert!(matches!(outside, OracleError::Outside { .. }), "{outside}");
            let successors = oracle.successors(&[Value::Int(0)]).unwrap();
            assert_eq!(successors.len(), 1);
            assert!(same(&successors[0][0], &Value::Int(1)));
            assert!(oracle.successors(&[Value::Int(2)]).unwrap().is_empty());
            let init = oracle.init_states().unwrap_err();
            assert!(
                matches!(&init, OracleError::Evaluation { definition, .. } if definition == "Init")
            );
            let node = oracle.init_node(&Value::Int(0)).unwrap_err();
            assert!(
                matches!(&node, OracleError::Evaluation { definition, .. } if definition == "InitNode")
            );
            assert!(same(
                &oracle.init_node(&Value::Int(1)).unwrap(),
                &Value::Int(2)
            ));
        },
    );
}

#[test]
fn a_step_of_one_parameter_is_refused() {
    let _peak_mb = in_own_process(module_path!(), "a_step_of_one_parameter_is_refused", || {
        let Err(error) = fixture_oracle("OracleArity") else {
            panic!("an oracle")
        };
        assert_eq!(
            error,
            OracleError::Arity {
                definition: "Step".to_owned(),
                expected: 2,
                found: 1
            }
        );
    });
}

#[test]
fn a_node_set_that_does_not_evaluate_is_an_error() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_node_set_that_does_not_evaluate_is_an_error",
        || {
            let Err(error) = fixture_oracle("OracleNode") else {
                panic!("an oracle")
            };
            assert!(
                matches!(&error, OracleError::Evaluation { definition, arguments, .. }
                    if definition == "Node" && arguments.is_empty()),
                "{error}"
            );
        },
    );
}

#[test]
fn a_node_specification_alone_has_no_init() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_node_specification_alone_has_no_init",
        || {
            let model = synod("oracle_without_init", &[], 3, 1, 1);
            let Err(error) = Oracle::new(&model) else {
                panic!("an oracle")
            };
            assert_eq!(error, OracleError::Missing("Init".to_owned()));
        },
    );
}

/// The resident memory of this process in MB, as `ps` reports it.
fn resident_mb() -> u64 {
    let output = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<u64>()
        .unwrap()
        / 1024
}

/// The seconds `each` takes over `items` on `threads` threads, thread `t` taking every
/// `threads`th item from item `t`.
fn timed<T: Sync>(items: &[T], threads: usize, each: impl Fn(&T) + Sync) -> f64 {
    let start = Instant::now();
    std::thread::scope(|scope| {
        for thread in 0..threads {
            let each = &each;
            let mine = items.iter().skip(thread).step_by(threads);
            let _handle = scope.spawn(move || mine.for_each(each));
        }
    });
    start.elapsed().as_secs_f64()
}

/// Times `Step` on 10,000 distinct pairs and `Next` on 10,000 states, sampled by a
/// breadth-first search through the oracle, on 1 to 12 threads, with the resident memory
/// after each pass. The pairs come from the first 100,000 states.
#[test]
#[ignore = "a measurement: run with --ignored --nocapture"]
fn measure_steps_and_successors() {
    let oracle = synod_oracle();
    let start = Instant::now();
    let sampled = reachable(100_000);
    let pairs = pairs(&sampled, 10_000);
    let states = &sampled[..10_000];
    println!(
        "sampled {} states and {} pairs in {:.2} s, {} MB",
        sampled.len(),
        pairs.len(),
        start.elapsed().as_secs_f64(),
        resident_mb()
    );
    for threads in [1, 4, 8, 12, 1, 8] {
        let step = timed(&pairs, threads, |(node, event)| {
            let _value: Value = oracle.step(node, event).unwrap();
        });
        let next = timed(states, threads, |state| {
            let _successors: Vec<Arc<[Value]>> = oracle.successors(state).unwrap();
        });
        println!(
            "{threads} threads: Step {:.2} us/pair, Next {:.1} us/state, {} MB",
            step * 1e6 / pairs.len() as f64,
            next * 1e6 / states.len() as f64,
            resident_mb()
        );
    }
}
