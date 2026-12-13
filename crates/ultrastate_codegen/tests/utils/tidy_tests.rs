// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/utils/tidy.rs`, compiled into the library: the rewrites are internal.

use crate::GenError;
use crate::utils::tidy::{regex, tidy};

#[test]
fn drops_a_widening_narrow_undoes() {
    assert_eq!(tidy("narrow(i32::from(s.level))").unwrap(), "s.level");
    assert_eq!(
        tidy("usize::try_from(i32::from(e_to))").unwrap(),
        "usize::try_from(e_to)"
    );
}

#[test]
fn compares_two_widened_fields_as_stored() {
    assert_eq!(
        tidy("i32::from(s.a) <= i32::from(e_b) && x").unwrap(),
        "s.a <= e_b && x"
    );
    assert_eq!(
        tidy("(i32::from(a) == i32::from(b)) || (i32::from(c) != i32::from(d))").unwrap(),
        "(a == b) || (c != d)"
    );
}

#[test]
fn keeps_the_widening_next_to_arithmetic() {
    for code in [
        "i32::from(a) < i32::from(b) + 1",
        "i32::from(a) < i32::from(b) * 2",
        "1 + i32::from(a) == i32::from(b)",
        "2 - i32::from(a) > i32::from(b)",
        "i32::from(a) >= i32::from(b) % 3",
    ] {
        assert_eq!(tidy(code).unwrap(), code);
    }
}

#[test]
fn keeps_the_widening_before_a_method_of_the_right_operand() {
    for code in [
        "i32::from(s.a) < i32::from(s.b).rem_euclid(300)",
        "i32::from(s.a) == i32::from(s.b).div_euclid(3) && true",
    ] {
        assert_eq!(tidy(code).unwrap(), code);
    }
}

#[test]
fn an_invalid_pattern_is_a_fault_of_the_generator() {
    assert!(matches!(regex("("), Err(GenError::Internal(_))));
    assert!(regex(r"\d+").unwrap().is_match("12"));
}
