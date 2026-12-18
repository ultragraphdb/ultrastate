// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Writes and the faults drawn for them.

use crate::utils_tests::disk::{answers, disk, every, put_durable, read_all, RW};
use ultrastate_sim::{Chooser, Disk, DiskError, DiskFaults};

const ALWAYS: u32 = 1_000_000;

/// A durable file `/f` of 2048 zeros, open under handle 0, with `faults`.
fn zeros(faults: DiskFaults) -> Disk {
    let mut d = disk();
    put_durable(&mut d, b"/f", &[0; 2048]);
    d.open(0, b"/f", RW, 0).unwrap();
    d.set_faults(faults);
    d
}

/// For every answer: what the write of 1024 sevens at 256 returned, and
/// what a read shows then.
fn each(faults: DiskFaults) -> Vec<(Result<usize, DiskError>, Vec<u8>)> {
    every(|c| {
        let mut d = zeros(faults);
        let r = d.write(0, 256, &[7; 1024], 0, c);
        (r, read_all(&mut d, b"/f").unwrap())
    })
}

fn sevens(bytes: &[u8]) -> usize {
    bytes.iter().filter(|&&b| b == 7).count()
}

#[test]
fn a_lost_write() {
    let reported = each(DiskFaults::NONE.with_lost_reported(ALWAYS));
    assert!(reported.contains(&(Err(DiskError::Io), vec![0; 2048])));
    let silent = each(DiskFaults::NONE.with_lost_silent(ALWAYS));
    assert!(silent.contains(&(Ok(1024), vec![0; 2048])));
}

#[test]
fn a_short_write_stops_at_a_sector() {
    let short = each(DiskFaults::NONE.with_short_write(ALWAYS));
    assert!(short.iter().any(|(r, b)| *r == Ok(256) && sevens(b) == 256));
    assert!(short.iter().any(|(r, b)| *r == Ok(768) && sevens(b) == 768));
    let mut d = zeros(DiskFaults::NONE.with_short_write(ALWAYS));
    assert_eq!(d.write(0, 0, &[7; 100], 0, &mut answers(&[1])), Ok(100));
}

#[test]
fn a_torn_write_keeps_whole_sectors() {
    let reported = each(DiskFaults::NONE.with_torn_reported(ALWAYS));
    assert!(reported
        .iter()
        .any(|(r, b)| *r == Err(DiskError::Io) && sevens(b) == 256));
    let silent = each(DiskFaults::NONE.with_torn_silent(ALWAYS));
    assert!(silent
        .iter()
        .any(|(r, b)| *r == Ok(1024) && sevens(b) == 768));
    let mut d = zeros(DiskFaults::NONE.with_torn_silent(ALWAYS));
    assert_eq!(d.write(0, 0, &[7; 100], 0, &mut answers(&[1])), Ok(100));
    assert_eq!(sevens(&read_all(&mut d, b"/f").unwrap()), 0);
    assert_eq!(d.counters().torn_silent(), 1);
}

#[test]
fn a_misdirected_write_lands_elsewhere() {
    let mut d = zeros(DiskFaults::NONE.with_misdirected_write(ALWAYS));
    assert_eq!(d.write(0, 0, &[7; 512], 0, &mut answers(&[1, 2])), Ok(512));
    let bytes = read_all(&mut d, b"/f").unwrap();
    assert_eq!(sevens(&bytes[..512]), 0);
    assert_eq!(sevens(&bytes[1536..]), 512);
    assert_eq!(d.misdirected_writes(), 1);
    assert_eq!(d.misdirected_write(0), Some((1536, 512)));
    assert_eq!(d.counters().misdirected_write(), 1);
    assert_eq!(d.write(0, 0, &[7; 2048], 0, &mut answers(&[1])), Ok(2048));
    assert_eq!(d.misdirected_writes(), 1);
}

#[test]
fn eight_misdirections_are_remembered() {
    let mut d = zeros(DiskFaults::NONE.with_misdirected_write(ALWAYS));
    for _ in 0..10 {
        assert_eq!(d.write(0, 0, &[7; 512], 0, &mut answers(&[1, 0])), Ok(512));
    }
    assert_eq!(d.misdirected_writes(), 10);
    assert_eq!(d.misdirected_write(1), None);
    assert_eq!(d.misdirected_write(2), Some((512, 512)));
    assert_eq!(d.misdirected_write(9), Some((512, 512)));
    assert_eq!(d.misdirected_write(10), None);
}

#[test]
fn a_placed_misdirection_without_another_place() {
    let mut d = zeros(DiskFaults::NONE);
    d.place(1, ultrastate_sim::PlacedFault::MisdirectedWrite);
    assert_eq!(
        d.write(0, 0, &[7; 4096], 1, &mut Chooser::seeded(0)),
        Ok(4096)
    );
    assert_eq!(sevens(&read_all(&mut d, b"/f").unwrap()), 4096);
    d.place(2, ultrastate_sim::PlacedFault::ShortWrite);
    assert_eq!(d.write(0, 0, &[8; 10], 2, &mut Chooser::seeded(0)), Ok(10));
    assert_eq!(d.misdirected_writes(), 0);
}

#[test]
fn a_write_of_nothing_meets_no_fault() {
    let mut d = zeros(DiskFaults::NONE.with_lost_reported(ALWAYS));
    assert_eq!(d.write(0, 0, b"", 0, &mut answers(&[1])), Ok(0));
    assert_eq!(d.counters().lost_reported(), 0);
}

#[test]
fn a_write_past_the_end_zeroes_the_gap() {
    let mut d = disk();
    put_durable(&mut d, b"/f", b"ab");
    d.open(0, b"/f", RW, 0).unwrap();
    assert_eq!(d.write(0, 5, b"z", 0, &mut Chooser::seeded(0)), Ok(1));
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"ab\0\0\0z");
    d.sync(0, 0, &mut Chooser::seeded(0)).unwrap();
    d.power_loss(&mut Chooser::seeded(0));
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"ab\0\0\0z");
}

#[test]
fn a_short_write_ends_only_at_a_boundary_inside_it() {
    let short = every(|c| {
        let mut d = zeros(DiskFaults::NONE.with_short_write(ALWAYS));
        d.write(0, 0, &[7; 1024], 0, c)
    });
    assert_eq!(short, [Ok(1024), Ok(512)]);
    let torn = every(|c| {
        let mut d = zeros(DiskFaults::NONE.with_torn_silent(ALWAYS));
        let _written: Result<usize, DiskError> = d.write(0, 0, &[7; 1536], 0, c);
        sevens(&read_all(&mut d, b"/f").unwrap())
    });
    assert_eq!(torn, [1536, 512, 1024]);
}

#[test]
fn a_short_write_of_pieces_keeps_their_order() {
    let mut d = zeros(DiskFaults::NONE.with_short_write(ALWAYS));
    let pieces: [&[u8]; 3] = [&[1; 300], &[2; 300], &[3; 424]];
    let mut c = answers(&[1, 0]);
    assert_eq!(d.write_gather(0, 0, &pieces, 0, &mut c), Ok(512));
    let bytes = read_all(&mut d, b"/f").unwrap();
    assert_eq!(bytes[..300], [1; 300]);
    assert_eq!(bytes[300..512], [2; 212]);
    assert_eq!(bytes[512..1024], [0; 512]);
}

#[test]
fn each_misdirection_is_remembered_where_it_went() {
    let mut d = zeros(DiskFaults::NONE.with_misdirected_write(ALWAYS));
    for i in 0..10u16 {
        assert_eq!(
            d.write(0, 0, &[7; 512], 0, &mut answers(&[1, i % 3])),
            Ok(512)
        );
    }
    let went: Vec<Option<(u64, u64)>> = (0..11).map(|n| d.misdirected_write(n)).collect();
    let mut want = vec![None, None];
    want.extend((2..10).map(|n| Some((512 * (n % 3 + 1), 512))));
    want.push(None);
    assert_eq!(went, want);
}

#[test]
fn a_write_as_long_as_the_file_past_its_end_can_land_at_its_start() {
    let mut d = disk();
    put_durable(&mut d, b"/f", &[1; 1024]);
    d.open(0, b"/f", RW, 0).unwrap();
    d.set_faults(DiskFaults::NONE.with_misdirected_write(ALWAYS));
    assert_eq!(
        d.write(0, 1024, &[7; 1024], 0, &mut answers(&[1, 0])),
        Ok(1024)
    );
    assert_eq!(d.misdirected_write(0), Some((0, 1024)));
    assert_eq!(read_all(&mut d, b"/f").unwrap(), [7; 1024]);
}
