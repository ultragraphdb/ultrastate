// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{IntSet, Value};

fn gapped() -> IntSet {
    IntSet::from(vec![-1, 3, 4, 5])
}

#[test]
fn an_interval_of_every_i64_takes_its_bounds() {
    let all = IntSet::interval(i64::MIN, i64::MAX);
    assert_eq!(all.count(), 1_u128 << 64);
    assert_eq!(all.span(), Some((i64::MIN, i64::MAX)));
    assert_eq!(all.nth(0), Some(i64::MIN));
    assert_eq!(all.nth((1 << 64) - 1), Some(i64::MAX));
    assert_eq!(all.nth(1 << 64), None);
    assert_eq!(all.union(&gapped()), all);
    assert_eq!(all.intersection(&gapped()), gapped());
    assert!(all.contains_all(&gapped()) && !gapped().contains_all(&all));
}

#[test]
fn a_set_is_read_by_its_values() {
    let set = gapped();
    assert_eq!(set.iter().collect::<Vec<_>>(), [-1, 3, 4, 5]);
    assert_eq!(
        (set.first(), set.last(), set.count()),
        (Some(-1), Some(5), 4)
    );
    assert_eq!(
        [0, 1, 3, 4].map(|i| set.nth(i)),
        [Some(-1), Some(3), Some(5), None]
    );
    assert!(set.contains(-1) && set.contains(4) && !set.contains(2) && !set.contains(6));
    assert_eq!(set.span(), None);
}

#[test]
fn the_empty_set_has_no_bounds() {
    let empty = IntSet::interval(1, 0);
    assert!(empty.is_empty() && empty.is_zero_based());
    assert_eq!(
        (empty.first(), empty.last(), empty.count()),
        (None, None, 0)
    );
    assert_eq!((empty.span(), empty.nth(0)), (None, None));
    assert!(gapped().contains_all(&empty));
}

#[test]
fn a_zero_based_set_is_an_interval_from_zero() {
    assert!(IntSet::interval(0, 4).is_zero_based());
    assert!(!IntSet::interval(1, 4).is_zero_based());
    assert!(!IntSet::from(vec![0, 2]).is_zero_based());
}

#[test]
fn a_union_joins_runs_that_touch() {
    let (low, high) = (IntSet::interval(0, 2), IntSet::interval(3, 5));
    assert_eq!(low.union(&high).runs(), [(0, 5)]);
    assert_eq!(low.union(&IntSet::interval(1, 1)), low);
    assert_eq!(low.union(&IntSet::interval(4, 4)).runs(), [(0, 2), (4, 4)]);
    assert!(low.intersection(&high).is_empty());
    assert_eq!(
        gapped().intersection(&IntSet::interval(-1, 4)).runs(),
        [(-1, -1), (3, 4)]
    );
}

#[test]
fn the_elements_of_a_value_are_integers_or_none() {
    let interval = IntSet::of_value(&Value::Interval(0, i32::MAX)).unwrap();
    assert_eq!(interval, Some(IntSet::interval(0, i64::from(i32::MAX))));
    let set = |values| IntSet::of_value(&Value::set(values).unwrap()).unwrap();
    assert_eq!(
        set(vec![Value::Int(4), Value::Int(1)]),
        Some(IntSet::from(vec![1, 4]))
    );
    assert_eq!(set(vec![Value::Bool(true)]), None);
    assert!(IntSet::of_value(&Value::Int(1)).is_err());
}
