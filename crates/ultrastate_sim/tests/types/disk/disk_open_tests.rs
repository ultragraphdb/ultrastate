// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Open and close.

use crate::utils_tests::disk::{config, disk, every, put, put_durable, read_all, DIR, NEW, RW};
use ultrastate_sim::{Chooser, Disk, DiskError, OpenFlags};

#[test]
fn open_refuses() {
    let mut d = Disk::new(config().with_max_files(1));
    put_durable(&mut d, b"/f", b"x");
    d.make_dir(b"/d", 0).unwrap();
    let cases: [(u32, &[u8], OpenFlags, DiskError); 10] = [
        (8, b"/f", RW, DiskError::BadHandle),
        (0, b"", RW, DiskError::Invalid),
        (0, b"/nope", RW, DiskError::NotFound),
        (0, b"/nope", NEW.with_directory(true), DiskError::NotFound),
        (0, b"/f", NEW.with_exclusive(true), DiskError::Exists),
        (0, b"/d", RW, DiskError::IsDirectory),
        (0, b"/d", DIR.with_truncate(true), DiskError::IsDirectory),
        (0, b"/f", DIR, DiskError::NotDirectory),
        (0, b"/x/y", NEW, DiskError::NotFound),
        (0, b"/g", NEW, DiskError::NoSpace),
    ];
    for (handle, path, flags, error) in cases {
        assert_eq!(d.open(handle, path, flags, 0), Err(error), "{path:?}");
    }
    assert_eq!(
        d.open(0, b"/d", DIR.with_create(true), 0),
        Err(DiskError::IsDirectory)
    );
    assert_eq!(d.open(0, b"/f/y", NEW, 0), Err(DiskError::NotDirectory));
    d.open(0, b"/f", RW, 0).unwrap();
    assert_eq!(d.open(0, b"/f", RW, 0), Err(DiskError::BadHandle));
    d.open(1, b"/d", DIR, 0).unwrap();
    d.open(2, b"/", DIR, 0).unwrap();
}

#[test]
fn close_refuses_a_handle_without_a_file() {
    let mut d = disk();
    assert_eq!(d.close(0, 0), Err(DiskError::BadHandle));
    assert_eq!(d.close(99, 0), Err(DiskError::BadHandle));
}

#[test]
fn a_truncate_is_an_unsynced_change() {
    let mut d = disk();
    put_durable(&mut d, b"/f", b"hello");
    d.open(0, b"/f", RW.with_truncate(true), 0).unwrap();
    assert_eq!(d.status(b"/f", 0).unwrap().size(), 0);
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        read_all(&mut d, b"/f").unwrap()
    });
    assert!(after.contains(&b"hello".to_vec()));
    assert!(after.contains(&Vec::new()));
}

#[test]
fn a_file_created_and_closed_without_a_name_synced() {
    let mut d = disk();
    put(&mut d, 0, b"/f", b"x");
    d.close(0, 0).unwrap();
    d.remove(b"/f", 0).unwrap();
    assert_eq!(d.status(b"/f", 0), Err(DiskError::NotFound));
    let mut c = Chooser::seeded(0);
    d.power_loss(&mut c);
    assert_eq!(d.status(b"/f", 0), Err(DiskError::NotFound));
    assert!(d.contents().is_empty());
}

#[test]
fn a_file_removed_while_open_lives_until_closed() {
    let mut d = disk();
    put(&mut d, 0, b"/f", b"x");
    d.remove(b"/f", 0).unwrap();
    let mut buf = [0; 1];
    assert_eq!(d.read(0, 0, &mut buf, 0, &mut Chooser::seeded(0)), Ok(1));
    d.close(0, 0).unwrap();
    put(&mut d, 0, b"/f", b"y");
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"y");
}
