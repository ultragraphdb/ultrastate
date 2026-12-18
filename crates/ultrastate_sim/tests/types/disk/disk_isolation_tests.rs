// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Each file keeps its own bytes and overlay: what a file shows on a disk
//! shared with others equals what it shows alone, and what a plain vector
//! of bytes given the same changes holds.

use crate::utils_tests::disk::{config, put_durable, read_all, NEW, RW};
use ultrastate_sim::{Chooser, Disk, PlacedFault};

/// What a read of a file shows after each step: a vector of bytes.
fn model(held: &mut Vec<u8>, bytes: &[u8], at: usize) {
    let off = at * 311 % 3000;
    let put = |into: &mut Vec<u8>, from: usize, piece: &[u8]| {
        if into.len() < from + piece.len() {
            into.resize(from + piece.len(), 0);
        }
        into[from..from + piece.len()].copy_from_slice(piece);
    };
    match at % 9 {
        0 | 1 => put(held, off, bytes),
        3 => held[off % 500] ^= 1 << (at % 8),
        4 => {
            let end = (off / 2 + 100).min(held.len());
            held[(off / 2).min(end)..end].fill(0);
        }
        5 => {
            if held.len() < off + 900 {
                held.resize(off + 900, 0);
            }
        }
        7 if at % 4 == 3 => held.clear(),
        8 => put(held, off + 3, &bytes[..100]),
        _ => {}
    }
}

/// One step on the file `path` open under `handle`, its bytes made from
/// `seed`; `op` numbers the operation that may meet a placed fault. The
/// `held` bytes follow it.
fn step(d: &mut Disk, path: &[u8], handle: u32, seed: u8, at: usize, op: u64, held: &mut Vec<u8>) {
    let q = &mut Chooser::seeded(0);
    let bytes: Vec<u8> = (0..700u32).map(|i| seed ^ (i as u8) | 1).collect();
    let off = (at * 311 % 3000) as u64;
    let done = match at % 9 {
        0 | 1 => d.write(handle, off, &bytes, 0, q).map(|_| ()),
        2 => {
            d.place(op, PlacedFault::Fail);
            d.sync(handle, op, q)
        }
        3 => d.flip_bit(path, off % 500, (at % 8) as u8),
        4 => d.punch(handle, off / 2, 100, 0, q),
        5 => d.reserve(handle, 0, off + 900, false, 0, q),
        6 => d.sync(handle, 0, q),
        7 => d
            .close(handle, 0)
            .and_then(|()| d.open(handle, path, RW.with_truncate(at % 4 == 3), 0)),
        _ => d.write(handle, off + 3, &bytes[..100], 0, q).map(|_| ()),
    };
    assert_eq!(done.is_err(), at % 9 == 2, "step {at}: {done:?}");
    model(held, &bytes, at);
    assert!(read_all(d, path).is_ok_and(|b| b == *held), "step {at}");
}

/// Whether `path` reads the same on both disks.
fn alike(one: &mut Disk, two: &mut Disk, path: &[u8]) -> bool {
    read_all(one, path) == read_all(two, path)
}

#[test]
fn a_file_shows_alone_what_it_shows_beside_others() {
    let roomy = config()
        .with_write_log_entries(64)
        .with_write_log_bytes(64 * 1024);
    let mut shared = Disk::new(roomy);
    let mut alone_a = Disk::new(roomy);
    let mut alone_b = Disk::new(roomy);
    for d in [&mut shared, &mut alone_a, &mut alone_b] {
        put_durable(d, b"/first", &[]);
    }
    put_durable(&mut shared, b"/a", &[5; 300]);
    put_durable(&mut shared, b"/b", &[6; 300]);
    put_durable(&mut alone_a, b"/a", &[5; 300]);
    put_durable(&mut alone_b, b"/z", &[]);
    put_durable(&mut alone_b, b"/b", &[6; 300]);
    shared.open(0, b"/a", RW, 0).unwrap();
    shared.open(1, b"/b", RW, 0).unwrap();
    alone_a.open(0, b"/a", RW, 0).unwrap();
    alone_b.open(1, b"/b", RW, 0).unwrap();
    shared.open(2, b"/first", NEW, 0).unwrap();
    let (mut a, mut b) = (vec![5; 300], vec![6; 300]);
    for at in 0..60 {
        let op = 2 * at as u64 + 1;
        step(&mut shared, b"/a", 0, 0x30, at, op, &mut a.clone());
        step(&mut alone_a, b"/a", 0, 0x30, at, op, &mut a);
        step(&mut shared, b"/b", 1, 0x50, at + 4, op + 1, &mut b.clone());
        step(&mut alone_b, b"/b", 1, 0x50, at + 4, op + 1, &mut b);
        assert!(alike(&mut shared, &mut alone_a, b"/a"), "/a at {at}");
        assert!(alike(&mut shared, &mut alone_b, b"/b"), "/b at {at}");
    }
    let q = &mut Chooser::seeded(0);
    shared.sync(0, 0, q).unwrap();
    shared.sync(1, 0, q).unwrap();
    alone_a.sync(0, 0, q).unwrap();
    alone_b.sync(1, 0, q).unwrap();
    for d in [&mut shared, &mut alone_a, &mut alone_b] {
        d.power_loss(&mut Chooser::seeded(0));
    }
    assert!(alike(&mut shared, &mut alone_a, b"/a"));
    assert!(alike(&mut shared, &mut alone_b, b"/b"));
}
