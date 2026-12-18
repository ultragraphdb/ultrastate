// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A power loss and the end of the process.

use crate::utils_tests::disk::{disk, every, put, put_durable, read_all, sync_path, NEW, RW};
use ultrastate_sim::{Chooser, Disk, DiskError, DiskFaults};

/// A file of two zeroed sectors, durable with its name.
fn two_sectors() -> Disk {
    let mut d = disk();
    put_durable(&mut d, b"/f", &[0; 1024]);
    d
}

#[test]
fn a_file_synced_its_directory_not() {
    let after = every(|c| {
        let mut d = disk();
        put(&mut d, 0, b"/a", b"hello");
        d.sync(0, 0, &mut Chooser::seeded(0)).unwrap();
        d.power_loss(c);
        read_all(&mut d, b"/a")
    });
    assert!(after.contains(&Err(DiskError::NotFound)));
    assert!(after.contains(&Ok(b"hello".to_vec())));
}

#[test]
fn two_writes_without_a_sync() {
    let after = every(|c| {
        let mut d = two_sectors();
        d.open(0, b"/f", RW, 0).unwrap();
        let mut quiet = Chooser::seeded(0);
        assert_eq!(d.write(0, 0, &[1; 512], 0, &mut quiet), Ok(512));
        assert_eq!(d.write(0, 512, &[2; 512], 0, &mut quiet), Ok(512));
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    let later_only = after.iter().any(|b| b[0] == 0 && b[512] == 2);
    assert!(later_only);
    assert!(after.iter().any(|b| b[0] == 1 && b[512] == 2));
    assert!(after.iter().any(|b| b[0] == 0 && b[512] == 0));
}

#[test]
fn a_name_without_a_sync_of_the_directory() {
    let after = every(|c| {
        let mut d = disk();
        put_durable(&mut d, b"/a", b"x");
        d.rename(b"/a", b"/b", 0).unwrap();
        d.power_loss(c);
        (d.status(b"/a", 0).is_ok(), d.status(b"/b", 0).is_ok())
    });
    assert!(after.contains(&(true, false)));
    assert!(after.contains(&(false, true)));
    assert!(!after.contains(&(true, true)));
    assert!(!after.contains(&(false, false)));
}

#[test]
fn any_sectors_keeps_a_later_sector_alone() {
    let after = every(|c| {
        let mut d = two_sectors();
        d.set_faults(DiskFaults::NONE.with_any_sectors(true));
        d.open(0, b"/f", RW, 0).unwrap();
        assert_eq!(
            d.write(0, 0, &[7; 1024], 0, &mut Chooser::seeded(0)),
            Ok(1024)
        );
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    assert!(after.iter().any(|b| b[0] == 0 && b[512] == 7));
    assert!(after.iter().any(|b| b[0] == 7 && b[512] == 0));
}

#[test]
fn without_any_sectors_a_write_is_cut_only_at_a_sector() {
    let after = every(|c| {
        let mut d = two_sectors();
        d.open(0, b"/f", RW, 0).unwrap();
        assert_eq!(
            d.write(0, 0, &[7; 1024], 0, &mut Chooser::seeded(0)),
            Ok(1024)
        );
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    assert!(after.iter().any(|b| b[0] == 7 && b[512] == 0));
    assert!(after.iter().all(|b| !(b[0] == 0 && b[512] == 7)));
    assert!(after.iter().all(|b| b[..512].iter().all(|&x| x == b[0])));
}

#[test]
fn a_write_within_a_sector_is_kept_or_lost_whole() {
    let after = every(|c| {
        let mut d = two_sectors();
        d.open(0, b"/f", RW, 0).unwrap();
        assert_eq!(
            d.write(0, 100, &[9; 200], 0, &mut Chooser::seeded(0)),
            Ok(200)
        );
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    assert_eq!(after.len(), 2);
    assert!(after
        .iter()
        .all(|b| b[100..300].iter().all(|&x| x == b[100])));
}

#[test]
fn the_process_ends() {
    let mut d = disk();
    put(&mut d, 0, b"/a", b"unsynced");
    d.make_dir(b"/d", 0).unwrap();
    d.process_exit();
    assert_eq!(d.close(0, 0), Err(DiskError::BadHandle));
    assert_eq!(read_all(&mut d, b"/a").unwrap(), b"unsynced");
    assert!(d.status(b"/d", 0).unwrap().is_dir());
    assert!(!d.is_durable());
}

#[test]
fn a_removed_file_still_open_is_gone_when_the_process_ends() {
    let mut d = disk();
    put_durable(&mut d, b"/a", b"x");
    d.open(1, b"/a", RW, 0).unwrap();
    d.remove(b"/a", 0).unwrap();
    let mut buf = [0; 1];
    assert_eq!(d.read(1, 0, &mut buf, 0, &mut Chooser::seeded(0)), Ok(1));
    d.process_exit();
    assert_eq!(d.status(b"/a", 0), Err(DiskError::NotFound));
    sync_path(&mut d, b"/");
    assert!(d.is_durable());
}

#[test]
fn a_power_loss_closes_every_handle() {
    let mut d = disk();
    d.open(0, b"/a", NEW, 0).unwrap();
    d.power_loss(&mut Chooser::seeded(1));
    assert_eq!(d.close(0, 0), Err(DiskError::BadHandle));
}

#[test]
fn a_truncate_and_a_growth_are_kept_or_lost() {
    let after = every(|c| {
        let mut d = disk();
        put_durable(&mut d, b"/f", &[5; 600]);
        d.open(0, b"/f", RW.with_truncate(true), 0).unwrap();
        let mut quiet = Chooser::seeded(0);
        d.reserve(0, 0, 100, false, 0, &mut quiet).unwrap();
        d.punch(0, 0, 10, 0, &mut quiet).unwrap();
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    let sizes: Vec<usize> = after.iter().map(Vec::len).collect();
    assert!(sizes.contains(&600));
    assert!(sizes.contains(&0));
    assert!(sizes.contains(&100));
}
