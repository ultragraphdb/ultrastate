// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::ArmPairs;

#[test]
fn an_arm_admits_its_exact_represented_and_sampled_pairs() {
    let pairs = ArmPairs::new("StartPolling", 0, 1_008, 1_152, 40_000);
    assert_eq!(pairs.tag(), "StartPolling");
    assert_eq!((pairs.exact(), pairs.represented()), (0, 1_008));
    assert_eq!((pairs.abstracted(), pairs.sampled()), (1_152, 40_000));
    assert_eq!(pairs.admitted(), 41_008);
    let exact = ArmPairs::new("Forget", 48, 0, 0, 40_000);
    assert_eq!((exact.refilled(), exact.admitted()), (0, 40_048));
    let refilled = exact.with_refilled(48);
    assert_eq!((refilled.refilled(), refilled.admitted()), (48, 40_096));
}

#[test]
fn the_admitted_pairs_saturate() {
    let pairs = ArmPairs::new("Go", u64::MAX, 1, 0, 1);
    assert_eq!(pairs.admitted(), u64::MAX);
}
