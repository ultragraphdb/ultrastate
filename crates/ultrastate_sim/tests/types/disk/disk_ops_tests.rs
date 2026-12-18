// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Read, sync, reserve and punch, with their faults by rate and by place.

use crate::utils_tests::disk::{answers, disk, every, put, put_durable, read_all, DIR, RW};
use ultrastate_sim::{Chooser, Disk, DiskError, DiskFaults, OpenFlags, PlacedFault};

const ALWAYS: u32 = 1_000_000;

/// A durable file `/f` of `len` bytes counting up, open under handle 0.
fn counting(len: usize) -> Disk {
    let bytes: Vec<u8> = (0..len).map(|i| (i / 512) as u8 + 1).collect();
    let mut d = disk();
    put_durable(&mut d, b"/f", &bytes);
    d.open(0, b"/f", RW, 0).unwrap();
    d
}

#[test]
fn a_read_stops_at_the_end() {
    let mut d = counting(1000);
    let mut q = Chooser::seeded(0);
    let mut buf = [0; 600];
    assert_eq!(d.read(0, 500, &mut buf, 0, &mut q), Ok(500));
    assert_eq!(d.read(0, 1000, &mut buf, 0, &mut q), Ok(0));
    assert_eq!(d.read(0, 5000, &mut buf, 0, &mut q), Ok(0));
    assert_eq!(d.read(0, 0, &mut [], 0, &mut q), Ok(0));
}

#[test]
fn a_read_refuses() {
    let mut d = counting(10);
    let mut q = Chooser::seeded(0);
    let mut buf = [0; 4];
    assert_eq!(d.read(5, 0, &mut buf, 0, &mut q), Err(DiskError::BadHandle));
    d.open(1, b"/", DIR, 0).unwrap();
    assert_eq!(
        d.read(1, 0, &mut buf, 0, &mut q),
        Err(DiskError::IsDirectory)
    );
    let write_only = OpenFlags::NONE.with_write(true);
    d.open(2, b"/f", write_only, 0).unwrap();
    assert_eq!(d.read(2, 0, &mut buf, 0, &mut q), Err(DiskError::BadHandle));
    d.open(3, b"/f", OpenFlags::NONE, 0).unwrap();
    assert_eq!(d.read(3, 0, &mut buf, 0, &mut q), Ok(4));
    assert_eq!(d.write(3, 0, b"x", 0, &mut q), Err(DiskError::BadHandle));
    assert_eq!(d.write(1, 0, b"x", 0, &mut q), Err(DiskError::IsDirectory));
    assert_eq!(d.write(9, 0, b"x", 0, &mut q), Err(DiskError::BadHandle));
    assert_eq!(d.write(0, 8190, b"xyz", 0, &mut q), Err(DiskError::NoSpace));
    assert_eq!(
        d.write(0, u64::MAX, b"xyz", 0, &mut q),
        Err(DiskError::NoSpace)
    );
    assert_eq!(d.write(0, 8189, b"xyz", 0, &mut q), Ok(3));
}

#[test]
fn a_read_error_stays_until_the_sector_is_written() {
    let mut d = counting(1024);
    d.set_faults(DiskFaults::NONE.with_read_error(ALWAYS));
    let mut buf = [0; 1024];
    let mut c = answers(&[1, 1]);
    assert_eq!(d.read(0, 0, &mut buf, 0, &mut c), Err(DiskError::Io));
    assert_eq!(d.counters().read_error(), 1);
    d.set_faults(DiskFaults::NONE);
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Err(DiskError::Io));
    assert_eq!(d.read(0, 0, &mut buf[..512], 0, q), Ok(512));
    assert_eq!(d.write(0, 512, &[9; 100], 0, q), Ok(100));
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Err(DiskError::Io));
    assert_eq!(d.write(0, 512, &[9; 512], 0, q), Ok(512));
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Ok(1024));
}

#[test]
fn a_read_error_is_repaired_by_a_punch_and_forgotten_with_its_file() {
    let mut d = counting(1024);
    d.set_faults(DiskFaults::NONE.with_read_error(ALWAYS));
    let mut buf = [0; 10];
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Err(DiskError::Io));
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Err(DiskError::Io));
    d.set_faults(DiskFaults::NONE);
    d.punch(0, 0, 512, 0, q).unwrap();
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Ok(10));
    assert_eq!(buf, [0; 10]);
    d.set_faults(DiskFaults::NONE.with_read_error(ALWAYS));
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Err(DiskError::Io));
    d.close(0, 0).unwrap();
    d.remove(b"/f", 0).unwrap();
    crate::utils_tests::disk::sync_path(&mut d, b"/");
    d.set_faults(DiskFaults::NONE);
    put(&mut d, 0, b"/f", &[1; 10]);
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Ok(10));
}

#[test]
fn the_table_of_bad_sectors_fills() {
    let mut d = Disk::new(crate::utils_tests::disk::config().with_read_error_sectors(1));
    put_durable(&mut d, b"/f", &[1; 2048]);
    d.open(0, b"/f", RW, 0).unwrap();
    d.set_faults(DiskFaults::NONE.with_read_error(ALWAYS));
    let q = &mut Chooser::seeded(0);
    let mut buf = [0; 512];
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Err(DiskError::Io));
    assert_eq!(d.read(0, 1024, &mut buf, 0, q), Err(DiskError::Io));
    d.set_faults(DiskFaults::NONE);
    assert_eq!(d.read(0, 1024, &mut buf, 0, q), Ok(512));
}

#[test]
fn a_misdirected_read() {
    let mut d = counting(2048);
    d.place(1, PlacedFault::MisdirectedRead);
    let mut buf = [0; 512];
    let mut c = answers(&[2]);
    assert_eq!(d.read(0, 0, &mut buf, 1, &mut c), Ok(512));
    assert_eq!(buf, [4; 512]);
    assert_eq!(d.counters().misdirected_read(), 1);
    assert_eq!(d.misdirected_reads(), 1);
    assert_eq!(d.misdirected_read(0), Some((1536, 512)));
    d.place(2, PlacedFault::MisdirectedRead);
    let mut whole = [0; 2048];
    assert_eq!(d.read(0, 0, &mut whole, 2, &mut c), Ok(2048));
    assert_eq!(whole[2047], 4);
    d.place(3, PlacedFault::MisdirectedRead);
    assert_eq!(d.read(0, 4096, &mut buf, 3, &mut c), Ok(0));
}

#[test]
fn a_read_placed_to_fail() {
    let mut d = counting(10);
    let mut buf = [0; 10];
    let q = &mut Chooser::seeded(0);
    d.place(1, PlacedFault::FailAfter);
    d.place(2, PlacedFault::TornSilent);
    assert_eq!(d.read(0, 0, &mut buf, 1, q), Err(DiskError::Io));
    assert_eq!(buf[0], 1);
    assert_eq!(d.read(0, 0, &mut buf, 2, q), Err(DiskError::Io));
    assert_eq!(d.counters().placed_fail(), 1);
    assert_eq!(d.counters().placed_fail_after(), 1);
}

#[test]
fn a_sync_placed_to_fail() {
    let mut d = counting(0);
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 0, b"ab", 0, q), Ok(2));
    d.place(1, PlacedFault::FailAfter);
    assert_eq!(d.sync(0, 1, q), Err(DiskError::Io));
    assert!(d.is_durable());
    assert_eq!(d.sync(7, 0, q), Err(DiskError::BadHandle));
    d.make_dir(b"/d", 0).unwrap();
    d.open(1, b"/", DIR, 0).unwrap();
    d.place(2, PlacedFault::FailAfter);
    assert_eq!(d.sync(1, 2, q), Err(DiskError::Io));
    assert!(d.is_durable());
    d.make_dir(b"/e", 0).unwrap();
    d.place(3, PlacedFault::Fail);
    assert_eq!(d.sync(1, 3, q), Err(DiskError::Io));
    assert_eq!(d.sync(1, 0, q), Ok(()));
    assert!(!d.is_durable());
    d.set_faults(DiskFaults::NONE.with_sync_fail(ALWAYS));
    assert_eq!(d.sync(1, 0, q), Err(DiskError::Io));
}

#[test]
fn reserve_and_punch() {
    let mut d = counting(1000);
    let q = &mut Chooser::seeded(0);
    d.reserve(0, 0, 500, false, 0, q).unwrap();
    assert_eq!(d.status(b"/f", 0).unwrap().size(), 1000);
    d.reserve(0, 1000, 1000, true, 0, q).unwrap();
    assert_eq!(d.status(b"/f", 0).unwrap().size(), 1000);
    d.reserve(0, 1000, 1000, false, 0, q).unwrap();
    assert_eq!(d.status(b"/f", 0).unwrap().size(), 2000);
    d.punch(0, 100, 50, 0, q).unwrap();
    let bytes = read_all(&mut d, b"/f").unwrap();
    assert_eq!(bytes[99..151], [[1].as_slice(), &[0; 50], &[1]].concat());
    assert_eq!(bytes[1999], 0);
    d.punch(0, 1900, u64::MAX, 0, q).unwrap();
    assert_eq!(d.status(b"/f", 0).unwrap().size(), 2000);
}

#[test]
fn reserve_and_punch_refuse() {
    let mut d = counting(10);
    let q = &mut Chooser::seeded(0);
    d.open(1, b"/", DIR, 0).unwrap();
    d.open(2, b"/f", OpenFlags::NONE.with_read(true), 0)
        .unwrap();
    for (handle, len, error) in [
        (9, 1, DiskError::BadHandle),
        (1, 1, DiskError::IsDirectory),
        (2, 1, DiskError::BadHandle),
        (0, 0, DiskError::Invalid),
    ] {
        assert_eq!(d.reserve(handle, 0, len, false, 0, q), Err(error));
        assert_eq!(d.punch(handle, 0, len, 0, q), Err(error));
    }
    assert_eq!(
        d.reserve(0, 8000, 500, false, 0, q),
        Err(DiskError::NoSpace)
    );
    assert_eq!(
        d.reserve(0, u64::MAX, 2, false, 0, q),
        Err(DiskError::NoSpace)
    );
    d.set_faults(
        DiskFaults::NONE
            .with_reserve_refused(ALWAYS)
            .with_punch_refused(ALWAYS),
    );
    assert_eq!(d.reserve(0, 0, 1, false, 0, q), Err(DiskError::NoSpace));
    assert_eq!(d.punch(0, 0, 1, 0, q), Err(DiskError::NotSupported));
    assert_eq!(d.counters().reserve_refused(), 1);
    assert_eq!(d.counters().punch_refused(), 1);
    d.set_faults(DiskFaults::NONE);
    for (op, fault) in [(1, PlacedFault::Fail), (2, PlacedFault::FailAfter)] {
        d.place(op, fault);
        assert_eq!(d.reserve(0, 0, 100, false, op, q), Err(DiskError::Io));
        d.place(op + 10, fault);
        assert_eq!(d.punch(0, 0, 5, op + 10, q), Err(DiskError::Io));
    }
    assert_eq!(d.status(b"/f", 0).unwrap().size(), 100);
    assert_eq!(read_all(&mut d, b"/f").unwrap()[..5], [0; 5]);
}

/// A durable file of 1024 bytes at `path` under `handle`, whose first
/// sector a read finds bad.
fn bad_first_sector(d: &mut Disk, path: &[u8], handle: u32) {
    put_durable(d, path, &[1; 1024]);
    d.open(handle, path, RW, 0).unwrap();
    d.set_faults(DiskFaults::NONE.with_read_error(ALWAYS));
    let mut buf = [0; 1];
    assert_eq!(
        d.read(handle, 0, &mut buf, 0, &mut Chooser::seeded(0)),
        Err(DiskError::Io)
    );
    d.set_faults(DiskFaults::NONE);
}

#[test]
fn bad_sectors_belong_to_their_file() {
    let mut d = disk();
    bad_first_sector(&mut d, b"/a", 0);
    bad_first_sector(&mut d, b"/b", 1);
    let q = &mut Chooser::seeded(0);
    let mut buf = [0; 1];
    assert_eq!(d.read(1, 0, &mut buf, 0, q), Err(DiskError::Io));
    assert_eq!(d.write(0, 0, &[2; 512], 0, q), Ok(512));
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Ok(1));
    assert_eq!(d.read(1, 0, &mut buf, 0, q), Err(DiskError::Io));
}

#[test]
fn a_file_gone_frees_its_bad_sectors() {
    let mut d = Disk::new(crate::utils_tests::disk::config().with_read_error_sectors(1));
    bad_first_sector(&mut d, b"/a", 0);
    d.close(0, 0).unwrap();
    d.remove(b"/a", 0).unwrap();
    crate::utils_tests::disk::sync_path(&mut d, b"/");
    bad_first_sector(&mut d, b"/b", 1);
    let mut buf = [0; 1];
    assert_eq!(
        d.read(1, 0, &mut buf, 0, &mut Chooser::seeded(0)),
        Err(DiskError::Io)
    );
}

#[test]
fn a_misdirected_read_avoids_every_place_it_overlaps() {
    let mut d = counting(2048);
    let from = every(|c| {
        let mut d = d.clone();
        d.place(1, PlacedFault::MisdirectedRead);
        let mut buf = [0; 512];
        assert_eq!(d.read(0, 1024, &mut buf, 1, c), Ok(512));
        d.misdirected_read(0)
    });
    assert_eq!(from, [Some((0, 512)), Some((512, 512)), Some((1536, 512))]);
    d.place(1, PlacedFault::MisdirectedRead);
    let mut buf = [0; 600];
    let mut c = answers(&[0]);
    assert_eq!(d.read(0, 100, &mut buf, 1, &mut c), Ok(600));
    assert_eq!(d.misdirected_read(0), Some((1024, 600)));
}

#[test]
fn a_read_error_falls_on_a_sector_of_the_read() {
    let mut d = counting(2048);
    d.set_faults(DiskFaults::NONE.with_read_error(ALWAYS));
    let mut buf = [0; 1024];
    assert_eq!(
        d.read(0, 512, &mut buf, 0, &mut answers(&[1, 1])),
        Err(DiskError::Io)
    );
    d.set_faults(DiskFaults::NONE);
    let q = &mut Chooser::seeded(0);
    let mut one = [0; 512];
    assert_eq!(d.read(0, 512, &mut one, 0, q), Ok(512));
    assert_eq!(d.read(0, 1024, &mut one, 0, q), Err(DiskError::Io));
    assert_eq!(d.read(0, 1536, &mut one, 0, q), Ok(512));
}

#[test]
fn a_second_bad_sector_of_a_file_is_kept_too() {
    let mut d = counting(1024);
    d.set_faults(DiskFaults::NONE.with_read_error(ALWAYS));
    let q = &mut Chooser::seeded(0);
    let mut buf = [0; 1];
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Err(DiskError::Io));
    assert_eq!(d.read(0, 512, &mut buf, 0, q), Err(DiskError::Io));
    d.set_faults(DiskFaults::NONE);
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Err(DiskError::Io));
    assert_eq!(d.read(0, 512, &mut buf, 0, q), Err(DiskError::Io));
}

#[test]
fn a_file_gone_leaves_the_bad_sectors_of_others() {
    let mut d = disk();
    bad_first_sector(&mut d, b"/a", 0);
    bad_first_sector(&mut d, b"/b", 1);
    d.close(0, 0).unwrap();
    d.remove(b"/a", 0).unwrap();
    crate::utils_tests::disk::sync_path(&mut d, b"/");
    let mut buf = [0; 1];
    assert_eq!(
        d.read(1, 0, &mut buf, 0, &mut Chooser::seeded(0)),
        Err(DiskError::Io)
    );
}

#[test]
fn a_reservation_up_to_the_largest_file_and_one_that_changes_nothing() {
    let mut d = counting(1000);
    let q = &mut Chooser::seeded(0);
    d.reserve(0, 0, 1000, false, 0, q).unwrap();
    assert_eq!(every(|c| d.clone().power_loss(c)).len(), 1);
    d.reserve(0, 0, 8192, false, 0, q).unwrap();
    assert_eq!(d.status(b"/f", 0).unwrap().size(), 8192);
}
