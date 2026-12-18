// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The rate of each fault.

use ultrastate_sim::DiskFaults;

#[test]
fn each_rate_is_set_and_read() {
    let f = DiskFaults::NONE
        .with_short_write(1)
        .with_torn_reported(2)
        .with_torn_silent(3)
        .with_lost_reported(4)
        .with_lost_silent(5)
        .with_misdirected_write(6)
        .with_read_error(7)
        .with_bit_flip(8)
        .with_sync_fail(9)
        .with_reserve_refused(10)
        .with_punch_refused(11)
        .with_any_sectors(true);
    let rates = [
        f.short_write(),
        f.torn_reported(),
        f.torn_silent(),
        f.lost_reported(),
        f.lost_silent(),
        f.misdirected_write(),
        f.read_error(),
        f.bit_flip(),
        f.sync_fail(),
        f.reserve_refused(),
        f.punch_refused(),
    ];
    assert_eq!(rates, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    assert!(f.any_sectors());
    assert_eq!(DiskFaults::NONE, DiskFaults::default());
    assert!(!DiskFaults::NONE.any_sectors());
}
