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

#[test]
fn an_open_handle_keeps_a_file_whose_name_is_gone_for_good() {
    let mut d = disk();
    put_durable(&mut d, b"/old", b"kept");
    d.open(0, b"/old", RW, 0).unwrap();
    d.open(1, b"/new", NEW, 0).unwrap();
    assert_eq!(d.write(1, 0, b"made", 0, &mut Chooser::seeded(0)), Ok(4));
    crate::utils_tests::disk::sync_path(&mut d, b"/");
    for (handle, path, held) in [(0, &b"/old"[..], b"kept"), (1, b"/new", b"made")] {
        d.remove(path, 0).unwrap();
        crate::utils_tests::disk::sync_path(&mut d, b"/");
        let mut buf = [0; 4];
        assert_eq!(
            d.read(handle, 0, &mut buf, 0, &mut Chooser::seeded(0)),
            Ok(4)
        );
        assert_eq!(&buf, held);
    }
}

#[test]
fn a_file_gone_frees_its_room() {
    let mut d = Disk::new(config().with_max_files(1).with_max_dirs(0));
    for round in 0..3u8 {
        put_durable(&mut d, b"/f", &[round; 3]);
        d.remove(b"/f", 0).unwrap();
        crate::utils_tests::disk::sync_path(&mut d, b"/");
    }
    put_durable(&mut d, b"/g", b"last");
    assert_eq!(read_all(&mut d, b"/g").unwrap(), b"last");
}

#[test]
fn a_path_as_long_as_the_disk_allows() {
    let mut d = disk();
    let mut path = vec![b'/'];
    path.extend([b'x'; 63]);
    d.open(0, &path, NEW, 0).unwrap();
    path.push(b'y');
    assert_eq!(d.open(1, &path, NEW, 0), Err(DiskError::NameTooLong));
}

#[test]
fn a_file_made_in_the_room_of_one_gone_starts_empty() {
    let mut d = Disk::new(config().with_max_files(1));
    put_durable(&mut d, b"/a", b"old");
    d.open(0, b"/a", RW, 0).unwrap();
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 0, b"unsynced", 0, q), Ok(8));
    assert_eq!(d.write(0, 20, b"poisoned", 0, q), Ok(8));
    d.place(1, ultrastate_sim::PlacedFault::Fail);
    assert_eq!(d.sync(0, 1, q), Err(DiskError::Io));
    assert_eq!(d.write(0, 40, b"listed", 0, q), Ok(6));
    d.close(0, 0).unwrap();
    d.remove(b"/a", 0).unwrap();
    crate::utils_tests::disk::sync_path(&mut d, b"/");
    put(&mut d, 0, b"/b", b"");
    assert_eq!(read_all(&mut d, b"/b").unwrap(), b"");
    assert_eq!(d.status(b"/b", 0).unwrap().size(), 0);
}

#[test]
fn a_nested_path_as_long_as_the_disk_allows() {
    let mut d = disk();
    d.make_dir(b"/d", 0).unwrap();
    let mut path = b"/d/".to_vec();
    path.extend([b'x'; 61]);
    d.open(0, &path, NEW, 0).unwrap();
    path.push(b'y');
    assert_eq!(d.open(1, &path, NEW, 0), Err(DiskError::NameTooLong));
    d.make_dir(b"/e", 0).unwrap();
    assert_eq!(d.status(b"/e", 0).unwrap().ino(), 4);
    d.make_dir(b"/g", 0).unwrap();
    assert_eq!(d.status(b"/g", 0).unwrap().ino(), 5);
}
