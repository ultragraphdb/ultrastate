// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Each fault counted on its own.

use crate::utils_tests::disk::{disk, put_durable, RW};
use ultrastate_sim::{Chooser, Disk, DiskFaultCounters, DiskFaults, PlacedFault};

const ALWAYS: u32 = 1_000_000;

/// A call that meets a fault.
type Call = fn(&mut Disk, &mut Chooser);

/// The count of one fault.
type Count = fn(DiskFaultCounters) -> u64;

/// A durable file of 2048 bytes, open under handle 0.
fn file() -> Disk {
    let mut d = disk();
    put_durable(&mut d, b"/f", &[1; 2048]);
    d.open(0, b"/f", RW, 0).unwrap();
    d
}

/// The counts after `run` twice on a fresh [`file`] with `faults`.
fn twice(faults: DiskFaults, run: Call) -> DiskFaultCounters {
    let mut d = file();
    d.set_faults(faults);
    let mut c = Chooser::seeded(3);
    run(&mut d, &mut c);
    run(&mut d, &mut c);
    d.counters()
}

fn write(d: &mut Disk, c: &mut Chooser) {
    assert!(
        d.write(0, 256, &[7; 1024], 0, c).is_ok() || d.counters() != DiskFaultCounters::default()
    );
}

fn read(d: &mut Disk, c: &mut Chooser) {
    let mut buf = [0; 512];
    assert!(
        d.read(0, 1536, &mut buf, 0, c).is_ok() || d.counters() != DiskFaultCounters::default()
    );
}

#[test]
fn each_rate_counts_its_fault_alone() {
    let none = DiskFaults::NONE;
    let cases: [(DiskFaults, Call, Count); 11] = [
        (none.with_short_write(ALWAYS), write, |n| n.short_write()),
        (none.with_torn_reported(ALWAYS), write, |n| {
            n.torn_reported()
        }),
        (none.with_torn_silent(ALWAYS), write, |n| n.torn_silent()),
        (none.with_lost_reported(ALWAYS), write, |n| {
            n.lost_reported()
        }),
        (none.with_lost_silent(ALWAYS), write, |n| n.lost_silent()),
        (
            none.with_misdirected_write(ALWAYS),
            |d, c| assert_eq!(d.write(0, 0, &[7; 512], 0, c), Ok(512)),
            |n| n.misdirected_write(),
        ),
        (none.with_bit_flip(ALWAYS), read, |n| n.bit_flip()),
        (
            none.with_sync_fail(ALWAYS),
            |d, c| assert!(d.sync(0, 0, c).is_err()),
            |n| n.sync_fail(),
        ),
        (
            none.with_reserve_refused(ALWAYS),
            |d, c| assert!(d.reserve(0, 0, 9, false, 0, c).is_err()),
            |n| n.reserve_refused(),
        ),
        (
            none.with_punch_refused(ALWAYS),
            |d, c| assert!(d.punch(0, 0, 9, 0, c).is_err()),
            |n| n.punch_refused(),
        ),
        (
            none.with_read_error(ALWAYS),
            |d, c| {
                let mut buf = [0; 1];
                let at = d.counters().read_error() * 512;
                assert!(d.read(0, at, &mut buf, 0, c).is_err());
            },
            |n| n.read_error(),
        ),
    ];
    for (faults, run, count) in cases {
        let n = twice(faults, run);
        assert_eq!(count(n), 2, "{faults:?}");
        let all = [
            n.short_write(),
            n.torn_reported(),
            n.torn_silent(),
            n.lost_reported(),
            n.lost_silent(),
            n.misdirected_write(),
            n.misdirected_read(),
            n.read_error(),
            n.bit_flip(),
            n.sync_fail(),
            n.reserve_refused(),
            n.punch_refused(),
            n.placed_fail(),
            n.placed_fail_after(),
        ];
        assert_eq!(all.iter().sum::<u64>(), 2, "{faults:?}");
    }
}

#[test]
fn each_placed_fault_counts_alone() {
    let cases: [(PlacedFault, Count); 4] = [
        (PlacedFault::Fail, |n| n.placed_fail()),
        (PlacedFault::FailAfter, |n| n.placed_fail_after()),
        (PlacedFault::MisdirectedRead, |n| n.misdirected_read()),
        (PlacedFault::ShortWrite, |n| n.short_write()),
    ];
    for (fault, count) in cases {
        let mut d = file();
        let mut c = Chooser::seeded(0);
        for op in [1, 2] {
            d.place(op, fault);
            let mut buf = [0; 512];
            let _read: Result<usize, ultrastate_sim::DiskError> =
                if fault == PlacedFault::ShortWrite {
                    d.write(0, 256, &[7; 1024], op, &mut c)
                } else {
                    d.read(0, 0, &mut buf, op, &mut c)
                };
        }
        assert_eq!(count(d.counters()), 2, "{fault:?}");
        assert_eq!(DiskFaultCounters::default().placed_fail(), 0);
    }
}
