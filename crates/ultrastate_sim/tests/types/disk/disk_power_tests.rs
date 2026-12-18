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

/// For every answer to a power loss: how many sevens each of the regions
/// `300..512`, `512..1024` and `1024..1400` holds, and anywhere else, after
/// an unsynced write of 1100 sevens at 300 with `faults`.
fn regions(faults: DiskFaults) -> Vec<[usize; 4]> {
    every(|c| {
        let mut d = disk();
        put_durable(&mut d, b"/f", &[0; 2048]);
        d.set_faults(faults);
        d.open(0, b"/f", RW, 0).unwrap();
        assert_eq!(
            d.write(0, 300, &[7; 1100], 0, &mut Chooser::seeded(0)),
            Ok(1100)
        );
        d.power_loss(c);
        let b = read_all(&mut d, b"/f").unwrap();
        let sevens = |r: &[u8]| r.iter().filter(|&&x| x == 7).count();
        let outside = sevens(&b[..300]) + sevens(&b[1400..]);
        [
            sevens(&b[300..512]),
            sevens(&b[512..1024]),
            sevens(&b[1024..1400]),
            outside,
        ]
    })
}

#[test]
fn a_power_loss_keeps_a_write_whole_lost_or_up_to_a_sector() {
    assert_eq!(
        regions(DiskFaults::NONE),
        [
            [0, 0, 0, 0],
            [212, 512, 376, 0],
            [212, 0, 0, 0],
            [212, 512, 0, 0]
        ]
    );
}

#[test]
fn a_power_loss_with_any_sectors_keeps_each_sector_on_its_own() {
    let mut seen = regions(DiskFaults::NONE.with_any_sectors(true));
    seen.sort_unstable();
    let mut all = Vec::new();
    for first in [0, 212] {
        for second in [0, 512] {
            for third in [0, 376] {
                all.push([first, second, third, 0]);
            }
        }
    }
    assert_eq!(seen, all);
}

/// What `/f`, durably `abcdef`, holds after an unsynced change `change` and
/// a power loss given `answer`, with `faults`.
fn after_loss(faults: DiskFaults, answer: &[u16], change: fn(&mut Disk)) -> Vec<u8> {
    let mut d = disk();
    put_durable(&mut d, b"/f", b"abcdefghijklmnopqrstuvwxyz");
    d.open(0, b"/f", RW, 0).unwrap();
    change(&mut d);
    d.set_faults(faults);
    d.power_loss(&mut crate::utils_tests::disk::answers(answer));
    read_all(&mut d, b"/f").unwrap()
}

#[test]
fn an_answer_of_one_keeps_an_unsynced_change() {
    let write = |d: &mut Disk| {
        assert_eq!(d.write(0, 1, b"XY", 0, &mut Chooser::seeded(0)), Ok(2));
    };
    let punch = |d: &mut Disk| assert!(d.punch(0, 1, 2, 0, &mut Chooser::seeded(0)).is_ok());
    let none = DiskFaults::NONE;
    assert_eq!(after_loss(none, &[1], write), b"aXYdefghijklmnopqrstuvwxyz");
    assert_eq!(after_loss(none, &[0], write), b"abcdefghijklmnopqrstuvwxyz");
    assert_eq!(
        after_loss(none, &[1], punch),
        b"a\0\0defghijklmnopqrstuvwxyz"
    );
    assert_eq!(after_loss(none, &[0], punch), b"abcdefghijklmnopqrstuvwxyz");
    let any = DiskFaults::NONE.with_any_sectors(true);
    let across = |d: &mut Disk| {
        assert_eq!(d.write(0, 510, b"PQRS", 0, &mut Chooser::seeded(0)), Ok(4));
    };
    let kept = after_loss(any, &[1, 0], across);
    assert_eq!((&kept[510..512], kept.len()), (&b"PQ"[..], 512));
    let other = after_loss(any, &[0, 1], across);
    assert_eq!((&other[510..514], other[26]), (&b"\0\0RS"[..], 0));
}
