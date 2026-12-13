// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of the set width in `src/types/generator/generator_items.rs`, compiled into the
//! library: `set_type` is internal.

use super::set_type;

#[test]
fn takes_the_smallest_type_with_a_bit_for_each_value() {
    let cases = [
        (1, "u8", 8),
        (8, "u8", 8),
        (9, "u16", 16),
        (16, "u16", 16),
        (17, "u32", 32),
        (32, "u32", 32),
        (33, "u64", 64),
        (64, "u64", 64),
    ];
    for (bits, name, width) in cases {
        assert_eq!(set_type(bits), (name, width), "{bits}");
    }
}
