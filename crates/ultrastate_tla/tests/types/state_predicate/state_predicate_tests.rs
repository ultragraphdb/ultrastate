// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::VecDeque;
use std::sync::Arc;

use ultrastate_tla::{Oracle, OracleError, StatePredicate, Value};

use crate::utils_tests::process::in_own_process;
use crate::utils_tests::raft_models;

fn texts(predicate: &StatePredicate) -> Vec<&str> {
    predicate
        .conjuncts()
        .iter()
        .map(StatePredicate::text)
        .collect()
}

#[test]
fn a_predicate_splits_through_conjunctions_quantifiers_implications_and_calls() {
    let name = "a_predicate_splits_through_conjunctions_quantifiers_implications_and_calls";
    let _mb = in_own_process(module_path!(), name, || {
        let models = raft_models();
        let ends = StatePredicate::new(&models[0], "EndsWithItsTerm").unwrap();
        assert_eq!(ends.text(), "EndsWithItsTerm");
        assert_eq!(
            texts(&ends),
            [
                "nodes[p].leads",
                "<<nodes[p].term, p, nodes[p].target>> \\in begun"
            ]
        );
        let stands = StatePredicate::new(&models[0], "StandsWhenReady").unwrap();
        assert!(stands.conjuncts().is_empty());
        let inv = StatePredicate::new(&models[0], "Inv").unwrap();
        let inv = texts(&inv);
        assert_eq!(inv.len(), 9);
        assert_eq!(inv[0], "nodes \\in [Server -> Node]");
        assert_eq!(inv[4], "nodes[p].me = p");
        // A call of one part stays whole.
        assert_eq!(inv[7], "StandsWhenReady");
    });
}

#[test]
fn a_predicate_holds_where_each_of_its_conjuncts_holds() {
    let name = "a_predicate_holds_where_each_of_its_conjuncts_holds";
    let _mb = in_own_process(module_path!(), name, || {
        let models = raft_models();
        // ThreeBuggy.cfg keeps a target when the term changes, which breaks EndsWithItsTerm.
        let model = &models[1];
        let oracle = Oracle::new(model).unwrap();
        let ends = StatePredicate::new(model, "EndsWithItsTerm").unwrap();
        let mut open: VecDeque<Arc<[Value]>> = oracle.init_states().unwrap().into();
        let (mut seen, mut broken) = (0, 0);
        while let Some(state) = open.pop_front() {
            seen += 1;
            if seen > 3000 {
                break;
            }
            let holds = ends.holds(&state).unwrap();
            let parts: Vec<bool> = (ends.conjuncts().iter())
                .map(|part| part.holds(&state).unwrap())
                .collect();
            assert_eq!(holds, parts.iter().all(|part| *part), "{parts:?}");
            if holds {
                open.extend(oracle.successors(&state).unwrap());
            } else {
                broken += 1;
            }
        }
        assert!(broken > 0, "no state of {seen} breaks EndsWithItsTerm");
    });
}

#[test]
fn a_missing_definition_or_one_with_parameters_is_refused() {
    let name = "a_missing_definition_or_one_with_parameters_is_refused";
    let _mb = in_own_process(module_path!(), name, || {
        let models = raft_models();
        let Err(OracleError::Missing(missing)) = StatePredicate::new(&models[0], "Absent") else {
            panic!("Absent was found");
        };
        assert_eq!(missing, "Absent");
        let Err(OracleError::NotApplicable { definition, .. }) =
            StatePredicate::new(&models[0], "InitNode")
        else {
            panic!("InitNode was accepted");
        };
        assert_eq!(definition, "InitNode");
    });
}
