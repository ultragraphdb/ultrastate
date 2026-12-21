// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_codegen::{IntRange, IntStorage};

#[test]
fn a_domain_is_stored_in_the_narrowest_type_that_holds_its_bounds() {
    let (signed, unsigned) = (IntStorage::Signed, IntStorage::Unsigned);
    for (lo, hi, by_sign, without) in [
        (0, 127, Some("i8"), Some("u8")),
        (0, 128, Some("i16"), Some("u8")),
        (0, 255, Some("i16"), Some("u8")),
        (0, 256, Some("i16"), Some("u16")),
        (0, 65_535, Some("i32"), Some("u16")),
        (0, 65_536, Some("i32"), Some("u32")),
        (0, i64::from(i32::MAX), Some("i32"), Some("u32")),
        (0, i64::from(u32::MAX), None, Some("u32")),
        (0, i64::from(u32::MAX) + 1, None, Some("u64")),
        (0, i64::MAX, None, Some("u64")),
        (-1, 0, Some("i8"), None),
        (-128, 127, Some("i8"), None),
        (-129, 0, Some("i16"), None),
        (-32_768, 32_767, Some("i16"), None),
        (-32_769, 0, Some("i32"), None),
        (i64::from(i32::MIN), 0, Some("i32"), None),
        (i64::from(i32::MIN) - 1, 0, None, None),
    ] {
        let range = IntRange::new(lo, hi);
        assert_eq!(signed.narrowest(&range), by_sign, "{lo}..={hi}");
        assert_eq!(unsigned.narrowest(&range), without, "{lo}..={hi}");
    }
}

#[test]
fn an_expression_computes_in_i32_or_in_i64() {
    let wide = IntRange::new(0, i64::from(i32::MAX) + 1);
    assert_eq!(IntStorage::default(), IntStorage::Signed);
    assert_eq!(IntStorage::Signed.compute(), "i32");
    assert!(!IntStorage::Signed.computes(&wide));
    assert_eq!(IntStorage::Unsigned.compute(), "i64");
    assert!(IntStorage::Unsigned.computes(&wide));
}
