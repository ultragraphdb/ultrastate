// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What of the disk goes into its digest.

use crate::utils_tests::disk::{config, disk, put, put_durable, sync_path, RW};
use ultrastate_sim::{Chooser, Digest, Digester, Disk, DiskFaults, PlacedFault};

pub fn digest(d: &Disk) -> u128 {
    let mut g = Digester::new();
    d.digest(&mut g);
    g.digest()
}

#[test]
fn the_same_contents_by_another_way() {
    let quiet = &mut Chooser::seeded(0);
    let mut one = disk();
    put_durable(&mut one, b"/a", b"xy");
    let mut two = disk();
    two.open(0, b"/a", RW.with_create(true), 0).unwrap();
    assert_eq!(two.write(0, 1, b"y", 0, quiet), Ok(1));
    assert_eq!(two.write(0, 0, b"x", 0, quiet), Ok(1));
    two.close(0, 0).unwrap();
    sync_path(&mut two, b"/a");
    sync_path(&mut two, b"/");
    assert_eq!(one.contents(), two.contents());
    assert_eq!(digest(&one), digest(&two));
}

#[test]
fn counters_and_notes_stay_out() {
    let mut one = disk();
    put_durable(&mut one, b"/a", b"xy");
    let two = one.clone();
    one.place(1, PlacedFault::Fail);
    assert_eq!(
        one.status(b"/", 1).map(|_| ()),
        Err(ultrastate_sim::DiskError::Io)
    );
    assert_ne!(one.counters(), two.counters());
    let mut three = two.clone();
    three.place(1, PlacedFault::Fail);
    assert_eq!(
        three.status(b"/", 1).map(|_| ()),
        Err(ultrastate_sim::DiskError::Io)
    );
    assert_eq!(digest(&one), digest(&three));
}

#[test]
fn one_durable_bit() {
    let mut one = disk();
    put_durable(&mut one, b"/a", &[0; 600]);
    let mut two = one.clone();
    assert_eq!(digest(&one), digest(&two));
    two.flip_bit(b"/a", 599, 3).unwrap();
    assert_ne!(digest(&one), digest(&two));
    one.flip_bit(b"/a", 599, 3).unwrap();
    assert_eq!(digest(&one), digest(&two));
}

#[test]
fn a_bit_flipped_in_an_unsynced_write_or_an_overlay() {
    let mut d = disk();
    put(&mut d, 0, b"/a", &[0; 600]);
    let before = digest(&d);
    d.flip_bit(b"/a", 10, 0).unwrap();
    assert_ne!(digest(&d), before);
    d.set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
    assert!(d.sync(0, 0, &mut Chooser::seeded(0)).is_err());
    let poisoned = digest(&d);
    d.flip_bit(b"/a", 20, 1).unwrap();
    assert_ne!(digest(&d), poisoned);
}

#[test]
fn the_rates_and_placed_faults_go_in() {
    let mut d = disk();
    let before = digest(&d);
    d.set_faults(DiskFaults::NONE.with_bit_flip(1));
    let rated = digest(&d);
    assert_ne!(rated, before);
    d.place(9, PlacedFault::Fail);
    assert_ne!(digest(&d), rated);
}

#[test]
fn a_kept_digest_is_checked_and_dropped() {
    let quiet = &mut Chooser::seeded(0);
    let mut d = Disk::new(config());
    put(&mut d, 0, b"/a", &[1; 100]);
    d.sync(0, 0, quiet).unwrap();
    let mut seen = vec![digest(&d)];
    let steps: [fn(&mut Disk); 6] = [
        |disk| {
            assert_eq!(
                disk.write(0, 50, &[2; 10], 0, &mut Chooser::seeded(0)),
                Ok(10)
            )
        },
        |disk| disk.sync(0, 0, &mut Chooser::seeded(0)).unwrap(),
        |disk| disk.punch(0, 0, 10, 0, &mut Chooser::seeded(0)).unwrap(),
        |disk| disk.sync(0, 0, &mut Chooser::seeded(0)).unwrap(),
        |disk| disk.flip_bit(b"/a", 0, 0).unwrap(),
        |disk| disk.power_loss(&mut Chooser::seeded(0)),
    ];
    for step in steps {
        step(&mut d);
        let now = digest(&d);
        assert_eq!(now, digest(&d));
        seen.push(now);
    }
    let fresh = Disk::new(config().with_check_digests(false));
    assert_eq!(digest(&fresh), digest(&Disk::new(config())));
    seen.dedup();
    assert!(seen.len() >= 5);
}

#[test]
fn what_a_failed_sync_left_goes_in() {
    let small = config().with_max_bytes_per_file(8);
    let left = |bytes: &[u8]| {
        let mut d = Disk::new(small);
        put_durable(&mut d, b"/f", b"");
        d.open(0, b"/f", RW, 0).unwrap();
        assert_eq!(
            d.write(0, 0, bytes, 0, &mut Chooser::seeded(0)),
            Ok(bytes.len())
        );
        d.place(1, PlacedFault::Fail);
        assert!(d.sync(0, 1, &mut Chooser::seeded(0)).is_err());
        digest(&d)
    };
    assert_eq!(left(b"abcdefgh"), left(b"abcdefgh"));
    assert_ne!(left(b"abcdefgh"), left(b"abcdefgz"));
    assert_ne!(left(b"ab"), left(b"az"));
}
