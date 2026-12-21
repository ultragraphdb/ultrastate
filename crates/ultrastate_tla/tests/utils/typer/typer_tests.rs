// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{IntDomain, IntSet, Refusal, TlaType};

use crate::typing_model::{refusal, type_of, unsupported};

fn int(name: &str, values: &[i64]) -> TlaType {
    TlaType::Int(IntDomain::new(Some(name), values.to_vec(), None))
}

#[test]
fn boolean_is_both_booleans() {
    assert_eq!(type_of("Flags"), TlaType::Bool(vec![false, true]));
}

#[test]
fn a_function_definition_or_parameters_have_no_set_type() {
    assert_eq!(unsupported("Fun"), "the function definition Fun");
    assert_eq!(unsupported("Param"), "Param, which takes parameters");
    assert_eq!(
        refusal("Absent"),
        (Refusal::MissingDefinition("Absent".to_owned()), None)
    );
}

#[test]
fn unbounded_domains_are_refused() {
    let unbounded = |domain: &str, line| (Refusal::UnboundedDomain(domain.to_owned()), Some(line));
    assert_eq!(refusal("Strings"), unbounded("STRING", 10));
    assert_eq!(refusal("Naturals"), unbounded("Nat", 11));
    assert_eq!(refusal("Anything"), unbounded("Any", 46));
}

#[test]
fn a_set_that_evaluates_to_neither_is_refused() {
    assert_eq!(
        unsupported("Pairs"),
        "Pairs: neither integers, strings, records nor booleans"
    );
    assert!(unsupported("Broken").starts_with("Broken: "));
}

#[test]
fn strings_records_or_booleans_written_otherwise_are_refused_as_such() {
    assert_eq!(
        unsupported("Words"),
        "Words: strings, which TLA-core types only as an enumeration of string literals"
    );
    assert_eq!(
        unsupported("Records"),
        "Records: records, which TLA-core types only as a record set [f : S]"
    );
    assert_eq!(
        unsupported("Truths"),
        "Truths: booleans, which TLA-core types only as BOOLEAN or an enumeration of TRUE and FALSE"
    );
}

#[test]
fn an_alias_takes_its_own_name() {
    assert_eq!(type_of("Alias"), int("Alias", &[0, 1, 2]));
    assert_eq!(type_of("B"), int("B", &[0, 1, 2]));
}

#[test]
fn a_definition_the_configuration_replaces_takes_the_replacement() {
    assert_eq!(type_of("Big"), int("Big", &[0, 1]));
    assert_eq!(type_of("Small"), int("Small", &[0, 1]));
}

#[test]
fn a_definition_the_configuration_gives_a_value_takes_the_value() {
    assert_eq!(type_of("Given"), int("Given", &[1, 2]));
    let TlaType::Enum(names) = type_of("Names") else {
        panic!("Names")
    };
    let mut values = names.values().to_vec();
    values.sort();
    assert_eq!(
        (names.name(), values),
        (Some("Names"), vec!["p".to_owned(), "q".to_owned()])
    );
    assert_eq!(
        refusal("Pair"),
        (
            Refusal::UnsupportedType(
                "Pair: neither integers, strings, records nor booleans".to_owned()
            ),
            Some(43)
        )
    );
}

#[test]
fn a_definition_that_reaches_itself_is_refused() {
    // A recursive definition stands at its RECURSIVE declaration.
    assert_eq!(refusal("R"), (Refusal::Recursion("R".to_owned()), Some(35)));
}

#[test]
fn a_nested_definition_is_typed_in_the_frame_of_its_call() {
    let TlaType::Record(record) = type_of("LetNested") else {
        panic!("LetNested")
    };
    assert_eq!(record.field("v").unwrap().ty(), &int("D", &[0, 1, 2]));
}

/// The integers of the definition `name`.
fn values(name: &str) -> IntSet {
    let TlaType::Int(domain) = type_of(name) else {
        panic!("{name}")
    };
    domain.values().clone()
}

/// Listing the two billion values of `Wider` would take tens of gigabytes: typing holds an
/// interval by its bounds.
#[test]
fn an_interval_over_constants_is_typed_from_its_bounds() {
    assert_eq!(values("Wider"), IntSet::interval(0, 1_999_999_999));
    assert_eq!(values("Shifted"), IntSet::interval(-1, 4));
    assert!(values("Backwards").is_empty());
    assert_eq!(values("Halved"), IntSet::interval(0, 1_000_000_000));
}

/// A bound past `i32` is left to `tla-rs`, which refuses it.
#[test]
fn an_interval_past_i32_is_refused() {
    assert!(unsupported("PastInt").contains("PastInt: "));
    assert!(unsupported("Computed").contains("Computed: "));
}

#[test]
fn a_set_with_a_gap_keeps_it() {
    assert_eq!(values("Gaps"), IntSet::from(vec![0, 4, 8, 9]));
    let model = crate::typing_model::model();
    let named = |name| model.interval_named(model.module().definition(name).unwrap());
    assert_eq!(named("Gaps"), None);
    assert_eq!(named("Big"), None, "the configuration replaces it");
    assert_eq!(named("Param"), None);
    assert_eq!(named("Fun"), None);
    assert_eq!(named("Small"), Some(IntSet::interval(0, 1)));
}
