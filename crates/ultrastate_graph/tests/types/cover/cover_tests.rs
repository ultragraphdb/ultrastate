// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Cover`.

use ultrastate_graph::Cover;

#[test]
fn a_signal_past_the_last_is_no_other_leafs() {
    // Two leaves of two signals each.
    let cover = Cover::<2, 4>::new(|_| "SIG");
    // Leaf 0, signal 2 of 2: past the last, it would be leaf 1's signal 0.
    cover.miss(0, 2, 2);
    assert_eq!(cover.missed(1, 0, 2), 0);
    assert_eq!(cover.missed(0, 2, 2), 0);
    // A place past what `usize` holds is no place, and no overflow.
    cover.miss(2, 1, usize::MAX);
    assert_eq!(cover.missed(2, 1, usize::MAX), 0);
    cover.miss(1, 1, 2);
    assert_eq!(cover.missed(1, 1, 2), 1);
}
