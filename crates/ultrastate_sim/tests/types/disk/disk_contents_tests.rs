// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a disk holds, taken as a value, and a disk started from it.

use crate::utils_tests::disk::DIR;
use crate::utils_tests::disk::{config, disk, every, put, put_durable, read_all, sync_path, RW};
use ultrastate_sim::{Chooser, Contents, Disk, DiskConfig, DiskError, DiskFaults};

/// A file `/a` holding `hello` and a directory `/d` holding `/d/b`.
fn start() -> Contents {
    let mut c = Contents::new(config());
    c.add_dir(b"/d").unwrap();
    c.add_file(b"/d/b", b"world").unwrap();
    c.add_file(b"/a", b"hello").unwrap();
    c
}

#[test]
fn a_crash_and_a_start() {
    let first = start();
    let after = every(|c| {
        let mut d = Disk::from_contents(config(), &first).unwrap();
        d.open(0, b"/a", RW, 0).unwrap();
        assert_eq!(d.write(0, 0, b"hello", 0, &mut Chooser::seeded(0)), Ok(5));
        d.sync(0, 0, &mut Chooser::seeded(0)).unwrap();
        d.power_loss(c);
        d.contents()
    });
    assert!(after.iter().all(|c| *c == first));
}

#[test]
fn a_start_from_contents() {
    let mut one = disk();
    put_durable(&mut one, b"/a", b"hello");
    one.make_dir(b"/d", 0).unwrap();
    put_durable(&mut one, b"/d/b", b"world");
    assert!(!one.is_durable());
    sync_path(&mut one, b"/");
    assert!(one.is_durable());
    let taken = one.contents();
    assert_eq!(taken, start());
    let mut two = Disk::from_contents(config(), &taken).unwrap();
    assert_eq!(two.contents(), taken);
    let faults = DiskFaults::NONE
        .with_bit_flip(300_000)
        .with_short_write(300_000)
        .with_sync_fail(300_000);
    one.set_faults(faults);
    two.set_faults(faults);
    let (mut c1, mut c2) = (Chooser::seeded(4), Chooser::seeded(4));
    for d in [&mut one, &mut two] {
        d.open(0, b"/d/b", RW, 0).unwrap();
    }
    for i in 0..40u64 {
        let mut buf = [0; 600];
        let r1 = (
            one.write(0, i * 7, &[i as u8; 600], 0, &mut c1),
            one.read(0, i, &mut buf, 0, &mut c1),
            one.sync(0, 0, &mut c1),
            one.status(b"/d/b", 0),
        );
        let mut buf2 = [0; 600];
        let r2 = (
            two.write(0, i * 7, &[i as u8; 600], 0, &mut c2),
            two.read(0, i, &mut buf2, 0, &mut c2),
            two.sync(0, 0, &mut c2),
            two.status(b"/d/b", 0),
        );
        assert_eq!(r1, r2);
        assert_eq!(buf, buf2);
    }
    assert_eq!(one.contents(), two.contents());
}

#[test]
fn something_is_not_durable() {
    let mut d = disk();
    put_durable(&mut d, b"/a", b"x");
    assert!(d.contents().durable());
    d.open(1, b"/a", RW, 0).unwrap();
    assert_eq!(d.write(1, 0, b"y", 0, &mut Chooser::seeded(0)), Ok(1));
    let c = d.contents();
    assert!(!c.durable());
    assert_eq!(c.file(b"/a"), Some(&b"y"[..]));
}

#[test]
fn a_name_not_yet_durable_or_moved() {
    let mut d = disk();
    put_durable(&mut d, b"/a", b"x");
    let mut renamed = d.clone();
    renamed.rename(b"/a", b"/b", 0).unwrap();
    assert!(!renamed.is_durable());
    renamed.process_exit();
    assert!(!renamed.is_durable());
    d.make_dir(b"/d", 0).unwrap();
    assert!(!d.is_durable());
    d.set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
    put(&mut d, 0, b"/a", b"y");
    assert!(d.sync(0, 0, &mut Chooser::seeded(0)).is_err());
    d.set_faults(DiskFaults::NONE);
    sync_path(&mut d, b"/");
    assert!(!d.is_durable());
}

#[test]
fn contents_into_allocates_nothing_and_needs_room() {
    let mut d = disk();
    put_durable(&mut d, b"/a", b"x");
    let mut out = Contents::new(config());
    d.contents_into(&mut out).unwrap();
    assert_eq!(out, d.contents());
    let mut small = Contents::new(config().with_max_files(1));
    assert_eq!(d.contents_into(&mut small), Err(DiskError::NoSpace));
    for c in [
        config().with_max_dirs(0),
        config().with_max_name_len(8),
        config().with_max_bytes_per_file(1),
    ] {
        assert_eq!(
            d.contents_into(&mut Contents::new(c)),
            Err(DiskError::NoSpace)
        );
    }
}

#[test]
fn a_start_from_contents_that_do_not_fit() {
    let tiny = DiskConfig::BASE
        .with_max_files(1)
        .with_max_dirs(1)
        .with_max_bytes_per_file(4)
        .with_max_name_len(8);
    let refused = |c: &Contents| Disk::from_contents(tiny, c).err();
    let mut c1 = Contents::new(config());
    c1.add_file(b"/big", b"hello").unwrap();
    assert_eq!(refused(&c1), Some(DiskError::NoSpace));
    let mut c2 = Contents::new(config());
    c2.add_file(b"/a", b"").unwrap();
    c2.add_file(b"/b", b"").unwrap();
    assert_eq!(refused(&c2), Some(DiskError::NoSpace));
    let mut c3 = Contents::new(config());
    for dir in [b"/d", b"/e", b"/f"] {
        c3.add_dir(dir).unwrap();
    }
    assert_eq!(refused(&c3), Some(DiskError::NoSpace));
    let mut c4 = Contents::new(config());
    c4.add_file(b"/longer_name", b"").unwrap();
    assert_eq!(refused(&c4), Some(DiskError::NameTooLong));
    let mut c5 = Contents::new(config());
    c5.add_file(b"/f", b"").unwrap();
    c5.add_file(b"/f/g", b"").unwrap();
    assert_eq!(refused(&c5), Some(DiskError::NotDirectory));
    let names = DiskConfig::BASE
        .with_max_files(0)
        .with_max_dirs(1)
        .with_max_name_len(8);
    let mut c6 = Contents::new(config());
    c6.add_dir(b"/d").unwrap();
    assert!(Disk::from_contents(names, &c6).is_ok());
    assert_eq!(
        Disk::from_contents(names, &start()).err(),
        Some(DiskError::NoSpace)
    );
    let mut c7 = Contents::new(config());
    c7.add_file(b"/x/y", b"").unwrap();
    assert_eq!(
        Disk::from_contents(config(), &c7).err(),
        Some(DiskError::NotFound)
    );
}

#[test]
fn read_errors_are_not_contents() {
    let mut d = disk();
    put_durable(&mut d, b"/a", &[1; 600]);
    let before = d.contents();
    d.set_faults(DiskFaults::NONE.with_read_error(1_000_000));
    assert_eq!(read_all(&mut d, b"/a"), Err(DiskError::Io));
    assert_eq!(d.contents(), before);
}

#[test]
fn a_start_with_a_file_as_large_as_the_disk_allows() {
    let small = config().with_max_bytes_per_file(4);
    let mut c = Contents::new(small);
    c.add_file(b"/f", b"abcd").unwrap();
    let mut d = Disk::from_contents(small, &c).unwrap();
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"abcd");
}

#[test]
fn names_durable_by_number_but_not_by_path() {
    let mut d = Disk::new(config().with_dir_log_entries(1));
    put_durable(&mut d, b"/a", b"1");
    put_durable(&mut d, b"/x", b"2");
    d.rename(b"/a", b"/c", 0).unwrap();
    d.open(0, b"/", DIR, 0).unwrap();
    d.set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
    assert_eq!(d.sync(0, 0, &mut Chooser::seeded(0)), Err(DiskError::Io));
    d.set_faults(DiskFaults::NONE);
    d.rename(b"/x", b"/y", 0).unwrap();
    assert_eq!(d.forced_dir_changes(), 1);
    d.sync(0, 0, &mut Chooser::seeded(0)).unwrap();
    d.close(0, 0).unwrap();
    assert!(!d.is_durable());
    assert!(!d.contents().durable());
    d.power_loss(&mut Chooser::seeded(0));
    assert!(d.is_durable());
    assert!(exists_all(&mut d, &[b"/a", b"/y"]));
}

fn exists_all(d: &mut Disk, paths: &[&[u8]]) -> bool {
    paths.iter().all(|p| d.status(p, 0).is_ok())
}

#[test]
fn a_failed_sync_of_a_punch_past_the_end_leaves_the_disk_durable() {
    let mut d = disk();
    put_durable(&mut d, b"/f", b"abc");
    d.open(0, b"/f", RW, 0).unwrap();
    let q = &mut Chooser::seeded(0);
    assert!(d.punch(0, 10, 5, 0, q).is_ok());
    d.place(1, ultrastate_sim::PlacedFault::Fail);
    assert_eq!(d.sync(0, 1, q), Err(ultrastate_sim::DiskError::Io));
    assert!(d.is_durable());
}
