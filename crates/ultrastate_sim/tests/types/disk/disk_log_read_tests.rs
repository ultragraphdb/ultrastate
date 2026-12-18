// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Reads through the unsynced list and the overlay, and bit flips in
//! each layer that holds a byte.

use crate::utils_tests::disk::{answers, disk, every, put, put_durable, read_all, RW};
use ultrastate_sim::{Chooser, Disk, DiskError, DiskFaults, PlacedFault};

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
fn a_bit_flips_on_the_way() {
    let mut d = counting(600);
    let held = read_all(&mut d, b"/f").unwrap();
    d.set_faults(DiskFaults::NONE.with_bit_flip(ALWAYS));
    let flipped = every(|c| {
        let mut d = d.clone();
        let mut buf = [0; 600];
        let n = d.read(0, 0, &mut buf, 0, c).unwrap();
        (n, buf.iter().zip(&held).filter(|(a, b)| a != b).count())
    });
    assert!(flipped.contains(&(600, 0)));
    assert!(flipped.contains(&(600, 1)));
}

#[test]
fn flip_bit_refuses() {
    let mut d = counting(10);
    d.make_dir(b"/d", 0).unwrap();
    assert_eq!(d.flip_bit(b"/f", 0, 8), Err(DiskError::Invalid));
    assert_eq!(d.flip_bit(b"/f", 10, 0), Err(DiskError::Invalid));
    assert_eq!(d.flip_bit(b"/nope", 0, 0), Err(DiskError::NotFound));
    assert_eq!(d.flip_bit(b"/d", 0, 0), Err(DiskError::IsDirectory));
    assert_eq!(d.flip_bit(b"", 0, 0), Err(DiskError::Invalid));
    d.flip_bit(b"/f", 9, 7).unwrap();
    assert_eq!(read_all(&mut d, b"/f").unwrap()[9], 1 ^ 0x80);
}

#[test]
fn flip_bit_reaches_unsynced_bytes_and_an_overlay() {
    let mut d = disk();
    put(&mut d, 0, b"/f", &[0; 10]);
    d.flip_bit(b"/f", 3, 0).unwrap();
    assert_eq!(read_all(&mut d, b"/f").unwrap()[3], 1);
    d.place(1, PlacedFault::Fail);
    assert!(d.sync(0, 1, &mut Chooser::seeded(0)).is_err());
    d.flip_bit(b"/f", 4, 1).unwrap();
    assert_eq!(read_all(&mut d, b"/f").unwrap()[3..5], [1, 2]);
    d.reserve(0, 0, 100, false, 0, &mut Chooser::seeded(0))
        .unwrap();
    d.flip_bit(b"/f", 50, 2).unwrap();
    assert_eq!(read_all(&mut d, b"/f").unwrap()[50], 4);
}

#[test]
fn a_bit_flips_where_the_chooser_says() {
    let mut d = counting(600);
    d.set_faults(DiskFaults::NONE.with_bit_flip(ALWAYS));
    let mut buf = [0; 600];
    assert_eq!(d.read(0, 0, &mut buf, 0, &mut answers(&[1, 1, 1])), Ok(600));
    assert_eq!(buf[599], 2 ^ 0x80);
    assert_eq!(buf[..599].iter().filter(|&&b| b == 1).count(), 512);
    assert_eq!(d.read(0, 0, &mut buf, 0, &mut answers(&[1, 2, 2])), Ok(600));
    assert_eq!(buf[300], 1 ^ 0x10);
}

#[test]
fn a_flipped_bit_stays_in_every_layer_that_holds_the_byte() {
    let mut d = disk();
    put_durable(&mut d, b"/f", &[0xFF; 300]);
    put_durable(&mut d, b"/g", &[0xFF; 300]);
    d.open(0, b"/f", RW, 0).unwrap();
    d.open(1, b"/g", RW, 0).unwrap();
    let q = &mut Chooser::seeded(0);
    d.flip_bit(b"/f", 7, 0).unwrap();
    assert_eq!(d.write(0, 100, &[0xF0; 10], 0, q), Ok(10));
    d.flip_bit(b"/f", 105, 7).unwrap();
    assert_eq!(d.write(1, 200, &[0x0F; 10], 0, q), Ok(10));
    d.place(1, PlacedFault::Fail);
    assert_eq!(d.sync(1, 1, q), Err(DiskError::Io));
    d.flip_bit(b"/g", 203, 0).unwrap();
    let f = read_all(&mut d, b"/f").unwrap();
    let g = read_all(&mut d, b"/g").unwrap();
    assert_eq!((f[7], f[104], f[105], f[106]), (0xFE, 0xF0, 0x70, 0xF0));
    assert_eq!((g[202], g[203], g[204]), (0x0F, 0x0E, 0x0F));
    assert_eq!(f.iter().filter(|&&b| b == 0xFF).count(), 289);
    d.sync(0, 0, q).unwrap();
    d.power_loss(q);
    let f_after = read_all(&mut d, b"/f").unwrap();
    assert_eq!((f_after[7], f_after[104], f_after[105]), (0xFE, 0xF0, 0x70));
    let g_after = read_all(&mut d, b"/g").unwrap();
    assert_eq!((g_after[202], g_after[203]), (0xFF, 0xFE));
}

#[test]
fn a_set_bit_flips_to_clear() {
    let mut d = counting(600);
    d.set_faults(DiskFaults::NONE.with_bit_flip(ALWAYS));
    let mut buf = [0; 600];
    assert_eq!(d.read(0, 0, &mut buf, 0, &mut answers(&[1, 2, 0])), Ok(600));
    assert_eq!(buf[300], 0);
}

#[test]
fn a_bit_flipped_where_one_unsynced_write_ends_and_another_begins() {
    let mut d = counting(0);
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 0, b"AAAA", 0, q), Ok(4));
    assert_eq!(d.write(0, 4, b"BBBB", 0, q), Ok(4));
    d.flip_bit(b"/f", 4, 0).unwrap();
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"AAAACBBB");
}

#[test]
fn a_read_zeroes_what_neither_disk_nor_list_holds() {
    let mut d = counting(0);
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 0, b"ab", 0, q), Ok(2));
    d.sync(0, 0, q).unwrap();
    assert_eq!(d.write(0, 10, b"z", 0, q), Ok(1));
    let mut buf = [0xEE; 11];
    assert_eq!(d.read(0, 0, &mut buf, 0, q), Ok(11));
    assert_eq!(&buf, b"ab\0\0\0\0\0\0\0\0z");
}

#[test]
fn a_read_from_inside_an_unsynced_write() {
    let mut d = counting(0);
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 0, b"ABCDEF", 0, q), Ok(6));
    let mut buf = [0; 2];
    assert_eq!(d.read(0, 2, &mut buf, 0, q), Ok(2));
    assert_eq!(&buf, b"CD");
}

#[test]
fn a_bit_flipped_past_what_is_durable_shows() {
    let mut d = counting(0);
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 0, b"ab", 0, q), Ok(2));
    d.sync(0, 0, q).unwrap();
    d.reserve(0, 0, 10, false, 0, q).unwrap();
    d.flip_bit(b"/f", 2, 0).unwrap();
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"ab\x01\0\0\0\0\0\0\0");
}

#[test]
fn a_bit_flipped_past_an_unsynced_write_leaves_the_next() {
    let mut d = counting(0);
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 0, &[0x10; 16], 0, q), Ok(16));
    d.sync(0, 0, q).unwrap();
    assert_eq!(d.write(0, 3, b"ABC", 0, q), Ok(3));
    assert_eq!(d.write(0, 10, b"DEFG", 0, q), Ok(4));
    d.flip_bit(b"/f", 7, 0).unwrap();
    let got = read_all(&mut d, b"/f").unwrap();
    assert_eq!((got[7], &got[10..14]), (0x11, &b"DEFG"[..]));
}

#[test]
fn a_failed_sync_after_emptying_hides_the_old_bytes() {
    let mut d = counting(0);
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 0, b"abcdef", 0, q), Ok(6));
    d.sync(0, 0, q).unwrap();
    d.close(0, 0).unwrap();
    d.open(0, b"/f", RW.with_truncate(true), 0).unwrap();
    assert_eq!(d.write(0, 3, b"X", 0, q), Ok(1));
    d.place(1, PlacedFault::Fail);
    assert_eq!(d.sync(0, 1, q), Err(DiskError::Io));
    d.reserve(0, 0, 6, false, 0, q).unwrap();
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"\0\0\0X\0\0");
}
