// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Faults placed on an operation by its number.

use crate::utils_tests::disk::{config, disk, put, put_durable, read_all, NEW, RW};
use ultrastate_sim::{Chooser, Disk, DiskError, PlacedFault};

#[test]
fn a_placed_fault_strikes_its_operation_and_no_other() {
    let mut d = disk();
    d.place(3, PlacedFault::Fail);
    let results: Vec<bool> = (1..=5).map(|op| d.status(b"/", op).is_ok()).collect();
    assert_eq!(results, [true, true, false, true, true]);
    assert_eq!(d.counters().placed_fail(), 1);
    assert!(d.status(b"/", 3).is_ok());
}

#[test]
fn failed_but_done() {
    let mut d = disk();
    put_durable(&mut d, b"/a", b"x");
    d.place(5, PlacedFault::FailAfter);
    assert_eq!(d.rename(b"/a", b"/b", 5), Err(DiskError::Io));
    assert_eq!(read_all(&mut d, b"/b").unwrap(), b"x");
    assert_eq!(d.status(b"/a", 0), Err(DiskError::NotFound));
    assert_eq!(d.counters().placed_fail_after(), 1);
}

#[test]
fn a_fault_placed_before_does_nothing() {
    let mut d = disk();
    put_durable(&mut d, b"/a", b"x");
    d.place(5, PlacedFault::TornSilent);
    assert_eq!(d.rename(b"/a", b"/b", 5), Err(DiskError::Io));
    assert!(d.status(b"/a", 0).is_ok());
    assert_eq!(d.remove(b"/a", 5), Ok(()));
}

#[test]
fn a_fault_placed_again_on_an_operation_replaces_the_first() {
    let mut d = disk();
    d.place(1, PlacedFault::Fail);
    d.place(1, PlacedFault::FailAfter);
    assert_eq!(d.make_dir(b"/d", 1), Err(DiskError::Io));
    assert!(d.status(b"/d", 0).is_ok());
    assert_eq!(d.counters().placed_fail(), 0);
}

#[test]
fn a_used_place_is_taken_again() {
    let mut d = Disk::new(config().with_placed_faults(1));
    d.place(1, PlacedFault::Fail);
    assert_eq!(d.status(b"/", 1), Err(DiskError::Io));
    d.place(2, PlacedFault::Fail);
    assert_eq!(d.status(b"/", 2), Err(DiskError::Io));
}

#[test]
#[should_panic(expected = "no room to place")]
fn a_full_table_refuses_another() {
    let mut d = Disk::new(config().with_placed_faults(1));
    d.place(1, PlacedFault::Fail);
    d.place(2, PlacedFault::Fail);
}

#[test]
#[should_panic(expected = "numbered from 1")]
fn operation_zero_takes_no_fault() {
    disk().place(0, PlacedFault::Fail);
}

#[test]
fn every_call_on_names_and_handles_fails_before_or_after() {
    for (fault, done) in [(PlacedFault::Fail, false), (PlacedFault::FailAfter, true)] {
        let mut d = disk();
        put_durable(&mut d, b"/a", b"x");
        for op in 1..=4 {
            d.place(op, fault);
        }
        assert_eq!(d.make_dir(b"/d", 1), Err(DiskError::Io));
        assert_eq!(d.remove(b"/a", 2), Err(DiskError::Io));
        assert_eq!(d.open(0, b"/n", NEW, 3), Err(DiskError::Io));
        assert_eq!(d.status(b"/", 4), Err(DiskError::Io));
        assert_eq!(d.status(b"/d", 0).is_ok(), done);
        assert_eq!(d.status(b"/a", 0).is_ok(), !done);
        assert_eq!(d.status(b"/n", 0).is_ok(), done);
        assert_eq!(d.close(0, 0), Err(DiskError::BadHandle));
    }
}

#[test]
fn a_close_that_fails_closes() {
    for fault in [PlacedFault::Fail, PlacedFault::FailAfter] {
        let mut d = disk();
        put(&mut d, 0, b"/a", b"x");
        d.place(1, fault);
        assert_eq!(d.close(0, 1), Err(DiskError::Io));
        assert_eq!(d.close(0, 0), Err(DiskError::BadHandle));
    }
    let mut d = disk();
    d.place(1, PlacedFault::Fail);
    assert_eq!(d.close(0, 1), Err(DiskError::BadHandle));
}

#[test]
fn an_open_placed_to_fail_after_that_fails_anyway() {
    let mut d = disk();
    d.place(1, PlacedFault::FailAfter);
    assert_eq!(d.open(0, b"/missing", RW, 1), Err(DiskError::Io));
    assert_eq!(d.counters().placed_fail_after(), 1);
}

#[test]
fn every_placed_fault_on_a_write() {
    let quiet = &mut Chooser::seeded(0);
    let cases = [
        (PlacedFault::Fail, Err(DiskError::Io), &b""[..]),
        (PlacedFault::MisdirectedRead, Err(DiskError::Io), b""),
        (PlacedFault::FailAfter, Err(DiskError::Io), b"abcd"),
        (PlacedFault::LostReported, Err(DiskError::Io), b""),
        (PlacedFault::LostSilent, Ok(4), b""),
        (PlacedFault::ShortWrite, Ok(4), b"abcd"),
        (PlacedFault::TornReported, Err(DiskError::Io), b""),
        (PlacedFault::TornSilent, Ok(4), b""),
        (PlacedFault::MisdirectedWrite, Ok(4), b"abcd"),
    ];
    for (fault, result, after) in cases {
        let mut d = disk();
        d.open(0, b"/f", NEW, 0).unwrap();
        d.place(1, fault);
        assert_eq!(d.write(0, 0, b"abcd", 1, quiet), result, "{fault:?}");
        assert_eq!(read_all(&mut d, b"/f").unwrap(), after, "{fault:?}");
    }
    let c = {
        let mut d = disk();
        d.open(0, b"/f", NEW, 0).unwrap();
        for (op, fault) in [
            PlacedFault::Fail,
            PlacedFault::FailAfter,
            PlacedFault::LostReported,
            PlacedFault::LostSilent,
            PlacedFault::TornReported,
            PlacedFault::TornSilent,
        ]
        .into_iter()
        .enumerate()
        {
            d.place(op as u64 + 1, fault);
            assert!(
                d.write(0, 0, b"abcd", op as u64 + 1, quiet).is_err()
                    || fault == PlacedFault::LostSilent
                    || fault == PlacedFault::TornSilent
            );
        }
        d.counters()
    };
    assert_eq!(
        (c.placed_fail(), c.placed_fail_after(), c.lost_reported()),
        (1, 1, 1)
    );
    assert_eq!(
        (c.lost_silent(), c.torn_reported(), c.torn_silent()),
        (1, 1, 1)
    );
}

#[test]
fn a_fault_placed_again_after_it_struck_strikes_again() {
    let mut d = disk();
    d.place(1, PlacedFault::Fail);
    assert_eq!(d.status(b"/", 1).map(|_| ()), Err(DiskError::Io));
    d.place(1, PlacedFault::Fail);
    assert_eq!(d.status(b"/", 1).map(|_| ()), Err(DiskError::Io));
    assert_eq!(d.counters().placed_fail(), 2);
}

#[test]
fn a_placed_misdirected_write_lands_elsewhere() {
    let mut d = disk();
    put_durable(&mut d, b"/f", &[0; 2048]);
    d.open(0, b"/f", RW, 0).unwrap();
    d.place(1, PlacedFault::MisdirectedWrite);
    let mut c = crate::utils_tests::disk::answers(&[1]);
    assert_eq!(d.write(0, 0, &[7; 512], 1, &mut c), Ok(512));
    assert_eq!(d.misdirected_write(0), Some((1024, 512)));
    let bytes = read_all(&mut d, b"/f").unwrap();
    assert_eq!(bytes[..512], [0; 512]);
    assert_eq!(bytes[1024..1536], [7; 512]);
}
