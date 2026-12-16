// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_codegen::{IntRange, SetDomain};

#[test]
fn a_domain_holds_its_values_in_order() {
    let domain = SetDomain::of([63, 0, 5, 5]).unwrap();
    assert_eq!(domain.values(), [0, 5, 63]);
    assert_eq!((domain.len(), domain.is_empty()), (3, false));
    assert_eq!(domain.hull(), IntRange::new(0, 63));
    assert_eq!(SetDomain::of(0..=63).unwrap().len(), 64);
}

#[test]
fn a_value_outside_a_bitset_has_no_domain() {
    for outside in [-1, 64, i64::MIN, i64::MAX] {
        assert_eq!(SetDomain::of([0, outside]), None, "{outside}");
    }
    for (lo, hi) in [(-1, 0), (0, 64), (i64::MIN, i64::MAX)] {
        assert_eq!(SetDomain::of_range(IntRange::new(lo, hi)), None);
    }
    let all = SetDomain::of_range(IntRange::new(0, 63)).unwrap();
    assert_eq!(all, SetDomain::of(0..=63).unwrap());
}

#[test]
fn the_empty_domain_is_that_of_no_value() {
    let empty = SetDomain::of([]).unwrap();
    assert_eq!(empty, SetDomain::EMPTY);
    assert_eq!((empty.len(), empty.is_empty()), (0, true));
    assert_eq!(empty.hull(), IntRange::point(0));
}

#[test]
fn a_join_holds_the_values_of_both() {
    let (low, high) = (
        SetDomain::of([0, 2]).unwrap(),
        SetDomain::of([2, 9]).unwrap(),
    );
    assert_eq!(low.join(&high).values(), [0, 2, 9]);
    assert_eq!(low.join(&SetDomain::EMPTY), low);
}
