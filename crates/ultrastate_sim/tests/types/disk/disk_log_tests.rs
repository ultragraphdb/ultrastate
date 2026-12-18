// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The list of unsynced writes: full, synced, failed, and durable writes.

use crate::utils_tests::disk::{config, disk, every, put, put_durable, read_all, NEW, RW};
use ultrastate_sim::{Chooser, Disk, DiskError, DiskFaults, PlacedFault};

/// A disk with room for `entries` unsynced writes of `bytes` bytes in all,
/// and a durable empty file `/f` open under handle 0.
fn with_list(entries: u32, bytes: usize) -> Disk {
    let mut d = Disk::new(
        config()
            .with_write_log_entries(entries)
            .with_write_log_bytes(bytes),
    );
    put_durable(&mut d, b"/f", &[]);
    d.open(0, b"/f", RW, 0).unwrap();
    d
}

fn write(d: &mut Disk, at: u64, bytes: &[u8]) -> Result<usize, DiskError> {
    d.write(0, at, bytes, 0, &mut Chooser::seeded(0))
}

#[test]
fn one_write_too_many() {
    let mut d = with_list(2, 4096);
    for i in 0..3u8 {
        assert_eq!(write(&mut d, u64::from(i) * 512, &[i + 1; 512]), Ok(512));
    }
    assert_eq!(d.forced_writes(), 1);
    assert_eq!(d.forced_dir_changes(), 0);
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    assert!(after.iter().all(|b| b.len() >= 512 && b[..512] == [1; 512]));
}

#[test]
fn a_full_arena_makes_the_oldest_durable() {
    let mut d = with_list(8, 1024);
    for i in 0..3u8 {
        assert_eq!(write(&mut d, u64::from(i) * 512, &[i + 1; 512]), Ok(512));
    }
    assert_eq!(d.forced_writes(), 1);
}

#[test]
fn enough_room() {
    let mut d = with_list(4, 4096);
    for i in 0..3u8 {
        assert_eq!(write(&mut d, u64::from(i) * 512, &[i + 1; 512]), Ok(512));
    }
    assert_eq!(d.forced_writes(), 0);
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    assert!(after.iter().any(Vec::is_empty));
}

#[test]
fn a_write_larger_than_the_list_is_durable_at_once() {
    let mut d = with_list(4, 1024);
    assert_eq!(write(&mut d, 0, &[1; 100]), Ok(100));
    assert_eq!(write(&mut d, 0, &[2; 2048]), Ok(2048));
    assert_eq!(d.forced_writes(), 2);
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    assert_eq!(after, vec![vec![2; 2048]]);
}

#[test]
fn a_failed_sync() {
    let mut d = with_list(8, 4096);
    assert_eq!(write(&mut d, 0, b"lost"), Ok(4));
    d.set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
    assert_eq!(d.sync(0, 0, &mut Chooser::seeded(0)), Err(DiskError::Io));
    assert_eq!(d.counters().sync_fail(), 1);
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"lost");
    d.set_faults(DiskFaults::NONE);
    assert_eq!(d.sync(0, 0, &mut Chooser::seeded(0)), Ok(()));
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"lost");
    assert!(!d.is_durable());
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    assert_eq!(after, vec![Vec::<u8>::new()]);
}

#[test]
fn a_write_after_a_failed_sync_is_durable_after_the_next() {
    let mut d = with_list(8, 4096);
    assert_eq!(write(&mut d, 0, b"lost"), Ok(4));
    d.place(1, PlacedFault::Fail);
    assert_eq!(d.sync(0, 1, &mut Chooser::seeded(0)), Err(DiskError::Io));
    assert_eq!(write(&mut d, 2, b"KEPT"), Ok(4));
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"loKEPT");
    assert_eq!(d.sync(0, 0, &mut Chooser::seeded(0)), Ok(()));
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    assert_eq!(after, vec![b"\0\0KEPT".to_vec()]);
}

#[test]
fn durable_without_a_sync() {
    let after = every(|c| {
        let mut d = disk();
        put_durable(&mut d, b"/f", &[]);
        d.open(0, b"/f", RW.with_durable(true), 0).unwrap();
        assert_eq!(write(&mut d, 0, &[4; 1024]), Ok(1024));
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    assert_eq!(after, vec![vec![4; 1024]]);
}

#[test]
fn the_same_write_to_another_file() {
    let after = every(|c| {
        let mut d = disk();
        put_durable(&mut d, b"/f", &[]);
        d.open(0, b"/f", RW, 0).unwrap();
        assert_eq!(write(&mut d, 0, &[4; 1024]), Ok(1024));
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    assert!(after.contains(&Vec::new()));
}

#[test]
fn a_durable_write_makes_the_earlier_writes_durable() {
    let mut d = disk();
    put_durable(&mut d, b"/f", &[]);
    d.open(0, b"/f", RW, 0).unwrap();
    assert_eq!(write(&mut d, 0, b"early"), Ok(5));
    d.open(1, b"/f", RW.with_durable(true), 0).unwrap();
    assert_eq!(d.write(1, 5, b"late", 0, &mut Chooser::seeded(0)), Ok(4));
    assert!(d.is_durable());
}

#[test]
fn a_durable_write_fails_as_a_sync_does() {
    let mut d = disk();
    d.open(0, b"/f", NEW.with_durable(true), 0).unwrap();
    d.set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
    assert_eq!(write(&mut d, 0, b"x"), Err(DiskError::Io));
    assert_eq!(d.counters().sync_fail(), 1);
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"x");
    assert_eq!(write(&mut d, 1, b""), Ok(0));
}

#[test]
fn a_durable_file_still_needs_its_name_synced() {
    let after = every(|c| {
        let mut d = disk();
        d.open(0, b"/f", NEW.with_durable(true), 0).unwrap();
        assert_eq!(write(&mut d, 0, b"x"), Ok(1));
        d.power_loss(c);
        d.status(b"/f", 0).is_ok()
    });
    assert!(after.contains(&false));
    assert!(after.contains(&true));
}

#[test]
fn every_kind_of_change_folds_into_what_a_failed_sync_leaves() {
    let mut d = disk();
    put_durable(&mut d, b"/f", b"hello world");
    d.open(0, b"/f", RW, 0).unwrap();
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 20, b"w", 0, q), Ok(1));
    d.punch(0, 0, 3, 0, q).unwrap();
    d.reserve(0, 0, 40, false, 0, q).unwrap();
    d.punch(0, 100, 5, 0, q).unwrap();
    let mut shown = vec![0; 40];
    shown[3..11].copy_from_slice(b"lo world");
    shown[20] = b'w';
    assert_eq!(read_all(&mut d, b"/f").unwrap(), shown);
    d.place(1, PlacedFault::Fail);
    assert_eq!(d.sync(0, 1, q), Err(DiskError::Io));
    assert_eq!(read_all(&mut d, b"/f").unwrap(), shown);
    d.open(1, b"/f", RW.with_truncate(true), 0).unwrap();
    assert_eq!(d.write(1, 2, b"ab", 0, q), Ok(2));
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"\0\0ab");
    d.place(2, PlacedFault::Fail);
    assert_eq!(d.sync(1, 2, q), Err(DiskError::Io));
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"\0\0ab");
    d.power_loss(q);
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"hello world");
}

#[test]
fn every_kind_of_change_made_durable_by_a_sync() {
    let mut d = disk();
    put_durable(&mut d, b"/f", b"hello");
    put_durable(&mut d, b"/e", b"");
    let q = &mut Chooser::seeded(0);
    d.open(0, b"/f", RW, 0).unwrap();
    d.punch(0, 100, 5, 0, q).unwrap();
    d.punch(0, 1, 2, 0, q).unwrap();
    d.reserve(0, 0, 3, false, 0, q).unwrap();
    d.reserve(0, 0, 8, false, 0, q).unwrap();
    d.sync(0, 0, q).unwrap();
    d.open(1, b"/e", RW.with_truncate(true), 0).unwrap();
    d.sync(1, 0, q).unwrap();
    assert!(d.is_durable());
    d.power_loss(q);
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"h\0\0lo\0\0\0");
    assert_eq!(read_all(&mut d, b"/e").unwrap(), b"");
}

#[test]
fn a_change_too_large_for_the_list_after_a_failed_sync() {
    let mut d = with_list(1, 8);
    assert_eq!(write(&mut d, 0, b"lost"), Ok(4));
    d.place(1, PlacedFault::Fail);
    assert_eq!(d.sync(0, 1, &mut Chooser::seeded(0)), Err(DiskError::Io));
    assert_eq!(write(&mut d, 10, &[7; 20]), Ok(20));
    let mut shown = b"lost".to_vec();
    shown.extend([0; 6]);
    shown.extend([7; 20]);
    assert_eq!(read_all(&mut d, b"/f").unwrap(), shown);
    d.power_loss(&mut Chooser::seeded(0));
    let mut durable = vec![0; 10];
    durable.extend([7; 20]);
    assert_eq!(read_all(&mut d, b"/f").unwrap(), durable);
}

#[test]
fn no_list_makes_every_kind_of_change_durable() {
    let mut d = with_list(0, 0);
    let q = &mut Chooser::seeded(0);
    assert_eq!(write(&mut d, 0, b"abcdef"), Ok(6));
    d.punch(0, 1, 2, 0, q).unwrap();
    d.reserve(0, 0, 9, false, 0, q).unwrap();
    d.open(1, b"/f", RW.with_truncate(true), 0).unwrap();
    assert_eq!(d.forced_writes(), 4);
    assert!(d.is_durable());
    d.power_loss(q);
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"");
}

#[test]
fn a_write_that_fills_the_list_exactly_waits_for_a_sync() {
    let mut d = with_list(4, 1024);
    assert_eq!(write(&mut d, 0, &[1; 512]), Ok(512));
    assert_eq!(write(&mut d, 512, &[2; 512]), Ok(512));
    assert_eq!(d.forced_writes(), 0);
    let mut whole = with_list(4, 1024);
    assert_eq!(write(&mut whole, 0, &[3; 1024]), Ok(1024));
    assert_eq!(whole.forced_writes(), 0);
    assert!(!whole.is_durable());
}

#[test]
fn a_large_write_makes_only_its_own_file_durable_first() {
    let mut d = with_list(8, 1024);
    put(&mut d, 1, b"/g", b"other");
    assert_eq!(write(&mut d, 0, b"first"), Ok(5));
    assert_eq!(write(&mut d, 0, &[9; 2000]), Ok(2000));
    assert_eq!(d.forced_writes(), 2);
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        (
            read_all(&mut d, b"/f").unwrap().len(),
            d.status(b"/g", 0).is_ok(),
        )
    });
    assert!(after.iter().all(|(len, _)| *len == 2000));
    assert!(after.iter().any(|(_, g)| !g));
}

#[test]
fn bytes_of_writes_still_unsynced_move_to_make_room() {
    let mut d = with_list(8, 1024);
    put_durable(&mut d, b"/g", b"");
    d.open(1, b"/g", RW, 0).unwrap();
    let q = &mut Chooser::seeded(0);
    assert_eq!(write(&mut d, 0, &[1; 400]), Ok(400));
    assert_eq!(d.write(1, 0, &[2; 400], 0, q), Ok(400));
    d.sync(0, 0, q).unwrap();
    assert_eq!(d.write(1, 400, &[3; 400], 0, q), Ok(400));
    assert_eq!(d.forced_writes(), 0);
    let mut g = vec![2; 400];
    g.extend([3; 400]);
    assert_eq!(read_all(&mut d, b"/g").unwrap(), g);
    d.sync(1, 0, q).unwrap();
    d.power_loss(q);
    assert_eq!(read_all(&mut d, b"/g").unwrap(), g);
    assert_eq!(read_all(&mut d, b"/f").unwrap(), vec![1; 400]);
}

#[test]
fn changes_made_durable_at_once_land_in_their_own_file() {
    let mut d = with_list(0, 0);
    put_durable(&mut d, b"/g", b"");
    d.open(1, b"/g", RW, 0).unwrap();
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(1, 3, b"xy", 0, q), Ok(2));
    assert_eq!(write(&mut d, 0, b"ab"), Ok(2));
    d.punch(1, 3, 1, 0, q).unwrap();
    d.reserve(1, 0, 7, false, 0, q).unwrap();
    d.power_loss(q);
    assert_eq!(read_all(&mut d, b"/g").unwrap(), b"\0\0\0\0y\0\0");
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"ab");
}

/// A disk whose list holds `bytes` bytes, with `/first` in data slot 0 and
/// `/f`, holding `held`, open under handle 0.
fn second_file(bytes: usize, held: &[u8]) -> Disk {
    let mut d = Disk::new(config().with_write_log_bytes(bytes));
    put_durable(&mut d, b"/first", b"one");
    put_durable(&mut d, b"/f", held);
    d.open(0, b"/f", RW, 0).unwrap();
    d
}

#[test]
fn a_write_too_large_for_the_list_past_the_end_keeps_what_was_there() {
    for first in [true, false] {
        let mut d = Disk::new(config().with_write_log_bytes(64));
        if !first {
            put_durable(&mut d, b"/first", b"one");
        }
        put_durable(&mut d, b"/f", b"abc");
        d.open(0, b"/f", RW, 0).unwrap();
        let q = &mut Chooser::seeded(0);
        assert_eq!(d.write(0, 10, &[9; 100], 0, q), Ok(100));
        let mut want = b"abc".to_vec();
        want.extend([0; 7]);
        want.extend([9; 100]);
        assert_eq!(read_all(&mut d, b"/f").unwrap(), want);
        if !first {
            assert_eq!(read_all(&mut d, b"/first").unwrap(), b"one");
        }
    }
}

#[test]
fn a_byte_that_fits_only_after_the_list_is_moved_up() {
    let mut d = second_file(1024, b"");
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 0, &[1; 512], 0, q), Ok(512));
    assert_eq!(d.write(0, 512, &[2; 512], 0, q), Ok(512));
    assert_eq!(d.write(0, 1024, &[3], 0, q), Ok(1));
    let mut want = vec![1; 512];
    want.extend([2; 512]);
    want.push(3);
    assert_eq!(read_all(&mut d, b"/f").unwrap(), want);
    assert_eq!(d.forced_writes(), 1);
}

#[test]
fn bytes_a_failed_sync_left_do_not_return_after_the_file_is_emptied() {
    let mut d = second_file(4096, &[1; 600]);
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 0, &[b'A'; 10], 0, q), Ok(10));
    d.place(1, PlacedFault::Fail);
    assert_eq!(d.sync(0, 1, q), Err(DiskError::Io));
    d.close(0, 0).unwrap();
    d.open(0, b"/f", RW.with_truncate(true), 0).unwrap();
    d.reserve(0, 0, 600, false, 0, q).unwrap();
    d.sync(0, 0, q).unwrap();
    assert_eq!(d.write(0, 100, b"D", 0, q), Ok(1));
    d.place(2, PlacedFault::Fail);
    assert_eq!(d.sync(0, 2, q), Err(DiskError::Io));
    let mut want = vec![0; 600];
    want[100] = b'D';
    assert_eq!(read_all(&mut d, b"/f").unwrap(), want);
}
