// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use ultrastate_tla::{Value, ValueKey};

use crate::utils_tests::synod_values::{Priest, pairs, reachable, synod_oracle};

fn key(value: &Value) -> ValueKey {
    ValueKey::new(value.clone()).unwrap()
}

/// Whether `tla-rs` finds `a` and `b` equal; values of kinds it cannot compare are not.
fn equal(a: &Value, b: &Value) -> bool {
    matches!(a.equals(b), Ok(true))
}

#[test]
#[expect(
    clippy::mutable_key_type,
    reason = "a ValueKey hashes by a fingerprint fixed when it is built"
)]
pub fn keys_are_equal_exactly_when_values_are() {
    let states = reachable(60);
    let mut sample: Vec<Value> = pairs(&states, 400)
        .into_iter()
        .flat_map(|(node, event)| [node, event])
        .collect();
    sample.extend(states.iter().map(|state| Value::tuple(state.to_vec())));
    let keys: Vec<ValueKey> = sample.iter().map(key).collect();
    let mut distinct = 0;
    for (i, a) in sample.iter().enumerate() {
        distinct += usize::from(sample[..i].iter().all(|b| !equal(a, b)));
        for (j, b) in sample.iter().enumerate() {
            assert_eq!(keys[i] == keys[j], equal(a, b), "{a} and {b}");
        }
    }
    let set: HashSet<ValueKey> = keys.into_iter().collect();
    assert_eq!(set.len(), distinct);
    assert!(distinct > 100, "{distinct}");
}

#[test]
fn a_record_written_in_another_order_is_the_same_key() {
    let oracle = synod_oracle();
    let written = oracle.record(vec![("b", Value::Int(1)), ("a", Value::Int(2))]);
    let reversed = oracle.record(vec![("a", Value::Int(2)), ("b", Value::Int(1))]);
    assert_eq!(key(&written), key(&reversed));
    assert_ne!(
        key(&Priest::initial(0).value()),
        key(&Priest::initial(1).value())
    );
}

#[test]
fn values_tla_rs_cannot_compare_are_different_keys() {
    assert_ne!(key(&Value::Int(1)), key(&Value::str("1")));
}
