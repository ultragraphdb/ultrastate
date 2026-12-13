// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_codegen::IntRange;

fn r(lo: i64, hi: i64) -> IntRange {
    IntRange::new(lo, hi)
}

#[test]
fn orders_its_bounds() {
    assert_eq!(r(3, -2), r(-2, 3));
    assert_eq!(IntRange::point(4), r(4, 4));
    assert_eq!((r(-2, 3).lo(), r(-2, 3).hi()), (-2, 3));
}

#[test]
fn hull_and_containment() {
    assert_eq!(r(0, 1).hull(&r(5, 6)), r(0, 6));
    assert!(r(0, 6).contains(&r(1, 5)));
    assert!(!r(1, 5).contains(&r(0, 5)));
    assert!(!r(1, 5).contains(&r(1, 6)));
}

#[test]
fn fits_i32_at_its_edges() {
    let min = i64::from(i32::MIN);
    let max = i64::from(i32::MAX);
    assert!(r(min, max).fits_i32());
    assert!(!r(min - 1, 0).fits_i32());
    assert!(!r(0, max + 1).fits_i32());
}

#[test]
fn adds_subtracts_and_negates() {
    assert_eq!(r(-1, 2).add(&r(3, 4)), Some(r(2, 6)));
    assert_eq!(r(-1, 2).sub(&r(3, 4)), Some(r(-5, -1)));
    assert_eq!(r(-1, 2).neg(), Some(r(-2, 1)));
    assert_eq!(r(i64::MAX, i64::MAX).add(&r(1, 1)), None);
    assert_eq!(r(i64::MIN, 0).sub(&r(1, 1)), None);
    assert_eq!(r(i64::MIN, 0).neg(), None);
}

#[test]
fn multiplies_by_the_corners() {
    assert_eq!(r(-2, 3).mul(&r(-4, 5)), Some(r(-12, 15)));
    assert_eq!(r(2, 3).mul(&r(4, 5)), Some(r(8, 15)));
    assert_eq!(r(i64::MAX, i64::MAX).mul(&r(2, 2)), None);
}

#[test]
fn remainder_is_the_dividend_below_the_divisor() {
    assert_eq!(r(0, 2).rem(&r(3, 5)), Some(r(0, 2)));
    assert_eq!(r(0, 9).rem(&r(3, 5)), Some(r(0, 4)));
    assert_eq!(r(-3, 1).rem(&r(3, 5)), Some(r(0, 4)));
    assert_eq!(r(0, 9).rem(&r(0, 5)), None);
}

#[test]
fn floor_division_by_the_corners() {
    assert_eq!(r(-7, 7).div(&r(2, 3)), Some(r(-4, 3)));
    assert_eq!(r(0, 9).div(&r(1, 1)), Some(r(0, 9)));
    assert_eq!(r(0, 9).div(&r(0, 3)), None);
}
