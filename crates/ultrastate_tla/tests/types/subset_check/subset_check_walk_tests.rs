// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{Location, Refusal};

use crate::utils_tests::{node_refusals, refusal_lines};

fn lines(expected: &[(&str, usize)]) -> Vec<(String, usize)> {
    expected
        .iter()
        .map(|(text, line)| ((*text).to_owned(), *line))
        .collect()
}

const NAT: &str = "the domain Nat has no upper bound";

#[test]
fn every_refused_construct_of_the_walk_is_named() {
    let expected = lines(&[
        (
            "the state variable v in a node specification; its step is a pure operator",
            5,
        ),
        (
            "the field name ranges over STRING, which has no upper bound",
            6,
        ),
        ("the field log ranges over Seq, which has no upper bound", 6),
        ("an operator passed as an argument", 13),
        ("an operator passed as an argument", 10),
        ("the operator G", 14),
        ("the domain STRING has no upper bound", 14),
    ]);
    assert_eq!(refusal_lines("WalkCases"), expected);
}

#[test]
fn every_part_of_an_expression_is_walked() {
    let expected = lines(&[
        (NAT, 9),
        (NAT, 10),
        (NAT, 11),
        (NAT, 12),
        (NAT, 13),
        (NAT, 14),
        (NAT, 15),
        ("the field f ranges over Seq, which has no upper bound", 16),
        (NAT, 16),
        ("a quantifier without a set", 17),
        (NAT, 17),
        (NAT, 18),
    ]);
    assert_eq!(refusal_lines("WalkPositions"), expected);
}

#[test]
fn the_arguments_of_a_parameterized_instance_are_walked() {
    assert_eq!(refusal_lines("ParamInstance"), lines(&[(NAT, 10)]));
}

#[test]
fn a_substitution_is_refused_where_the_instance_writes_it() {
    assert_eq!(
        node_refusals("SubstInstance"),
        [(
            Refusal::UnboundedDomain("Nat".to_owned()),
            Some(Location::new("SubstInstance", 8, 34))
        )]
    );
}

#[test]
pub fn impure_and_unbounded_standard_operators_are_refused_by_name() {
    let impure = |name: &str| {
        format!("the standard operator {name}, which is not a pure, deterministic function")
    };
    let expected = vec![
        (impure("RandomElement"), 8),
        (impure("JavaTime"), 8),
        (impure("TLCGet"), 8),
        (impure("TLCSet"), 8),
        ("the domain Any has no upper bound".to_owned(), 9),
        ("the domain Infinity has no upper bound".to_owned(), 9),
        (impure("RandomSubset"), 9),
    ];
    assert_eq!(refusal_lines("Impure"), expected);
}

#[test]
fn sequences_of_a_constant_capacity_are_in_tla_core() {
    assert_eq!(node_refusals("SeqNode"), vec![]);
}

#[test]
fn a_bseq_other_than_bounded_seqs_is_refused_where_it_is_defined() {
    let found = node_refusals("SeqRedefined");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, Refusal::RedefinedBSeq);
    assert_eq!(found[0].1.as_ref().map(Location::line), Some(5));
}

#[test]
fn a_capacity_that_is_not_a_constant_is_refused_as_written() {
    let expected = lines(&[(
        "the capacity Len(s.q) of BSeq, which is not a constant non-negative integer",
        11,
    )]);
    assert_eq!(refusal_lines("SeqCapacity"), expected);
}

#[test]
fn sequences_without_a_capacity_or_over_an_unbounded_set_are_refused() {
    let expected = lines(&[
        ("the field q ranges over Seq, which has no upper bound", 5),
        (NAT, 5),
    ]);
    assert_eq!(refusal_lines("SeqUnbounded"), expected);
}
