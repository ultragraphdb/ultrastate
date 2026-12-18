// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A disk built, and the chooser it shares.

use super::disk_digest_tests::digest;
use crate::utils_tests::disk::{answers, config, disk, put_durable, NEW, RW};
use ultrastate_sim::{
    Asked, Chooser, Disk, DiskConfig, DiskError, DiskFaults, Fault, Kind, Script,
};

/// Every call with every fault at a fifth, from `seed`: what each returned,
/// and the digest and contents at the end.
fn run(seed: u64) -> (Vec<String>, u128, ultrastate_sim::Contents) {
    let mut d = disk();
    d.set_faults(
        DiskFaults::NONE
            .with_short_write(200_000)
            .with_torn_reported(200_000)
            .with_torn_silent(200_000)
            .with_lost_reported(200_000)
            .with_lost_silent(200_000)
            .with_misdirected_write(200_000)
            .with_read_error(200_000)
            .with_bit_flip(200_000)
            .with_sync_fail(200_000)
            .with_reserve_refused(200_000)
            .with_punch_refused(200_000),
    );
    let mut c = Chooser::seeded(seed);
    let mut log = Vec::new();
    d.open(0, b"/f", NEW, 0).unwrap();
    for i in 0..30u64 {
        let mut buf = [0u8; 700];
        log.push(format!(
            "{:?}",
            d.write(0, i * 300, &[i as u8; 1100], 0, &mut c)
        ));
        log.push(format!("{:?}", d.read(0, i * 200, &mut buf, 0, &mut c)));
        log.push(format!("{buf:?}"));
        log.push(format!("{:?}", d.sync(0, 0, &mut c)));
        log.push(format!(
            "{:?}",
            d.reserve(0, 0, 4096, i % 2 == 0, 0, &mut c)
        ));
        log.push(format!("{:?}", d.punch(0, i * 100, 300, 0, &mut c)));
        if i % 10 == 9 {
            d.power_loss(&mut c);
            log.push(format!("{:?}", d.open(0, b"/f", NEW, 0)));
        }
    }
    (log, digest(&d), d.contents())
}

#[test]
fn a_seed_repeats_a_run() {
    let (log, dg, contents) = run(11);
    assert_eq!(run(11), (log.clone(), dg, contents));
    assert_ne!(run(12).0, log);
}

#[test]
fn one_chooser_for_disk_and_network() {
    let mut d = disk();
    d.open(0, b"/f", NEW, 0).unwrap();
    d.set_faults(DiskFaults::NONE.with_sync_fail(1));
    let mut c = answers(&[1, 1, 0]);
    assert_eq!(d.sync(0, 0, &mut c), Err(DiskError::Io));
    assert_eq!(c.below(Kind::Pick, 2), 1);
    assert_eq!(d.sync(0, 0, &mut c), Ok(()));
    let asked: Vec<Asked> = c
        .script()
        .unwrap()
        .asked()
        .iter()
        .map(|a| a.asked())
        .collect();
    assert_eq!(
        asked,
        [
            Asked::Fault(Fault::SYNC_FAIL),
            Asked::Draw(Kind::Pick),
            Asked::Fault(Fault::SYNC_FAIL)
        ]
    );
}

#[test]
fn a_list_from_another_run() {
    let mut d = disk();
    d.open(0, b"/f", NEW, 0).unwrap();
    d.set_faults(DiskFaults::NONE.with_sync_fail(1));
    let mut c = Chooser::scripted(Script::new(&[0, 5], 9));
    assert_eq!(d.sync(0, 0, &mut c), Ok(()));
    assert_eq!(d.sync(0, 0, &mut c), Ok(()));
    assert_eq!(c.script().unwrap().departed(), Some(1));
}

#[test]
fn an_empty_disk_holds_the_root() {
    let mut d = disk();
    assert_eq!(d.config(), config());
    assert_eq!(d.faults(), DiskFaults::NONE);
    let root = d.status(b"/", 0).unwrap();
    assert!(root.is_dir());
    assert_eq!((root.size(), root.links(), root.ino()), (0, 1, 1));
    assert!(d.is_durable());
    assert!(d.contents().is_empty());
    assert_eq!((d.forced_writes(), d.forced_dir_changes()), (0, 0));
    assert_eq!((d.misdirected_writes(), d.misdirected_reads()), (0, 0));
    assert_eq!(d.misdirected_write(0), None);
    assert_eq!(d.misdirected_read(0), None);
}

#[test]
fn a_disk_without_names_has_no_root() {
    let mut d = Disk::new(DiskConfig::BASE);
    assert_eq!(d.status(b"/", 0), Err(DiskError::Invalid));
    assert_eq!(d.open(0, b"/", RW, 0), Err(DiskError::BadHandle));
}

#[test]
#[should_panic(expected = "sector")]
fn a_sector_of_another_size_is_refused() {
    let _disk = Disk::new(config().with_sector_size(1000));
}

#[test]
fn a_sector_of_4096_bytes() {
    let mut d = Disk::new(config().with_sector_size(4096));
    put_durable(&mut d, b"/a", &[1; 5000]);
    assert_eq!(d.status(b"/a", 0).unwrap().size(), 5000);
}
