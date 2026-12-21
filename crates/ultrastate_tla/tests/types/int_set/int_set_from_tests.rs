// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::IntSet;

#[test]
fn values_in_any_order_become_runs() {
    let set = IntSet::from(vec![5, 1, 0, 1, 7, 6]);
    assert_eq!(set.runs(), [(0, 1), (5, 7)]);
    assert_eq!([0, 1, 5, 6, 7].into_iter().collect::<IntSet>(), set);
    assert_eq!(IntSet::from(vec![]), IntSet::default());
}
