// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Rename, remove, make a directory, and status.

use crate::utils_tests::disk::{config, disk, every, put, put_durable, read_all, sync_path};
use ultrastate_sim::{Disk, DiskError};

#[test]
fn a_rename_replaces_a_file() {
    let mut d = disk();
    put_durable(&mut d, b"/a", b"new");
    put_durable(&mut d, b"/b", b"old");
    d.rename(b"/a", b"/b", 0).unwrap();
    assert_eq!(read_all(&mut d, b"/b").unwrap(), b"new");
    assert_eq!(d.status(b"/a", 0), Err(DiskError::NotFound));
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        (read_all(&mut d, b"/a").ok(), read_all(&mut d, b"/b").ok())
    });
    assert!(after.contains(&(Some(b"new".to_vec()), Some(b"old".to_vec()))));
    assert!(after.contains(&(None, Some(b"new".to_vec()))));
}

#[test]
fn a_rename_onto_itself_does_nothing() {
    let mut d = disk();
    put_durable(&mut d, b"/a", b"x");
    d.rename(b"/a", b"//a/.", 0).unwrap();
    assert!(d.is_durable());
}

#[test]
fn a_rename_refuses() {
    let mut d = disk();
    put_durable(&mut d, b"/f", b"x");
    put_durable(&mut d, b"/g", b"x");
    d.make_dir(b"/d", 0).unwrap();
    d.make_dir(b"/e", 0).unwrap();
    d.make_dir(b"/e/x", 0).unwrap();
    assert_eq!(d.rename(b"/", b"/z", 0), Err(DiskError::Busy));
    assert_eq!(d.rename(b"/f", b"/", 0), Err(DiskError::Busy));
    assert_eq!(d.rename(b"/nope", b"/z", 0), Err(DiskError::NotFound));
    assert_eq!(d.rename(b"/f", b"/nope/z", 0), Err(DiskError::NotFound));
    assert_eq!(d.rename(b"/f", b"/g/z", 0), Err(DiskError::NotDirectory));
    assert_eq!(d.rename(b"/d", b"/d/z", 0), Err(DiskError::Invalid));
    assert_eq!(d.rename(b"/d", b"/f", 0), Err(DiskError::NotDirectory));
    assert_eq!(d.rename(b"/f", b"/d", 0), Err(DiskError::IsDirectory));
    assert_eq!(d.rename(b"/d", b"/e", 0), Err(DiskError::NotEmpty));
    assert_eq!(d.rename(b"", b"/e", 0), Err(DiskError::Invalid));
    assert_eq!(d.rename(b"/f", b"", 0), Err(DiskError::Invalid));
    assert_eq!(d.rename(b"/e/x", b"/d", 0), Ok(()));
    assert_eq!(d.rename(b"/dd", b"/d/z", 0), Err(DiskError::NotFound));
}

#[test]
fn a_directory_moves_with_what_it_holds() {
    let mut d = disk();
    d.make_dir(b"/d", 0).unwrap();
    put_durable(&mut d, b"/d/f", b"x");
    d.make_dir(b"/d/s", 0).unwrap();
    d.make_dir(b"/e", 0).unwrap();
    sync_path(&mut d, b"/");
    sync_path(&mut d, b"/d");
    sync_path(&mut d, b"/e");
    d.rename(b"/d", b"/e/moved", 0).unwrap();
    assert_eq!(read_all(&mut d, b"/e/moved/f").unwrap(), b"x");
    assert!(d.status(b"/e/moved/s", 0).unwrap().is_dir());
    assert_eq!(d.status(b"/d/f", 0), Err(DiskError::NotFound));
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        (
            d.status(b"/d/f", 0).is_ok(),
            d.status(b"/e/moved/f", 0).is_ok(),
        )
    });
    assert!(after.contains(&(true, false)));
    assert!(after.contains(&(false, true)));
    sync_path(&mut d, b"/");
    sync_path(&mut d, b"/e");
    assert!(d.is_durable());
    d.power_loss(&mut crate::utils_tests::disk::answers(&[]));
    assert_eq!(read_all(&mut d, b"/e/moved/f").unwrap(), b"x");
}

#[test]
fn a_moved_directory_whose_names_grow_too_long() {
    let mut d = Disk::new(config().with_max_name_len(8));
    d.make_dir(b"/d", 0).unwrap();
    put(&mut d, 0, b"/d/abcd", b"");
    d.make_dir(b"/long", 0).unwrap();
    assert_eq!(d.rename(b"/d", b"/long/d", 0), Err(DiskError::NameTooLong));
    assert_eq!(d.rename(b"/d", b"/dd", 0), Ok(()));
    assert!(d.status(b"/dd/abcd", 0).is_ok());
}

#[test]
fn a_rename_replaces_an_empty_directory() {
    let mut d = disk();
    d.make_dir(b"/d", 0).unwrap();
    d.make_dir(b"/e", 0).unwrap();
    d.rename(b"/d", b"/e", 0).unwrap();
    assert!(d.status(b"/e", 0).unwrap().is_dir());
    assert_eq!(d.status(b"/d", 0), Err(DiskError::NotFound));
}

#[test]
fn remove_refuses_and_removes() {
    let mut d = disk();
    put_durable(&mut d, b"/f", b"x");
    d.make_dir(b"/d", 0).unwrap();
    assert_eq!(d.remove(b"/", 0), Err(DiskError::IsDirectory));
    assert_eq!(d.remove(b"/d", 0), Err(DiskError::IsDirectory));
    assert_eq!(d.remove(b"/nope", 0), Err(DiskError::NotFound));
    assert_eq!(d.remove(b"", 0), Err(DiskError::Invalid));
    d.remove(b"/f", 0).unwrap();
    assert_eq!(d.status(b"/f", 0), Err(DiskError::NotFound));
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        read_all(&mut d, b"/f").ok()
    });
    assert!(after.contains(&None));
    assert!(after.contains(&Some(b"x".to_vec())));
}

#[test]
fn make_dir_refuses() {
    let mut d = Disk::new(config().with_max_files(1).with_max_dirs(1));
    put_durable(&mut d, b"/f", b"x");
    assert_eq!(d.make_dir(b"/f", 0), Err(DiskError::Exists));
    assert_eq!(d.make_dir(b"/", 0), Err(DiskError::Exists));
    assert_eq!(d.make_dir(b"/x/y", 0), Err(DiskError::NotFound));
    assert_eq!(d.make_dir(b"/f/y", 0), Err(DiskError::NotDirectory));
    assert_eq!(d.make_dir(b"", 0), Err(DiskError::Invalid));
    d.make_dir(b"/d", 0).unwrap();
    assert_eq!(d.make_dir(b"/e", 0), Err(DiskError::NoSpace));
}

#[test]
fn status_tells_size_links_and_number() {
    let mut d = disk();
    put(&mut d, 0, b"/a", &[1; 300]);
    let s = d.status(b"a", 0).unwrap();
    assert!(!s.is_dir());
    assert_eq!((s.size(), s.links(), s.ino()), (300, 1, 2));
    put(&mut d, 1, b"/b", b"");
    d.close(1, 0).unwrap();
    assert_eq!(d.status(b"/b", 0).unwrap().ino(), 3);
    d.make_dir(b"/d", 0).unwrap();
    assert_eq!(d.status(b"/d", 0).unwrap().ino(), 4);

    assert_eq!(d.status(b"", 0), Err(DiskError::Invalid));
    let long = [b'x'; 100];
    assert_eq!(d.status(&long, 0), Err(DiskError::NameTooLong));
    assert!(d.status(b"/a\0", 0).is_ok());
    d.remove(b"/a", 0).unwrap();
    assert_eq!(d.status(b"/a", 0), Err(DiskError::NotFound));
}
