// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a disk holds, as a value.

use crate::utils_tests::disk::config;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use ultrastate_sim::{Contents, DiskError};

fn hash(c: &Contents) -> u64 {
    let mut h = DefaultHasher::new();
    c.hash(&mut h);
    h.finish()
}

#[test]
fn entries_keep_the_order_of_their_paths() {
    let mut c = Contents::new(config());
    assert!(c.is_empty() && c.durable());
    c.add_file(b"/b", b"two").unwrap();
    c.add_dir(b"/a").unwrap();
    c.add_file(b"a/x", b"one").unwrap();
    assert_eq!(c.len(), 3);
    assert!(!c.is_empty());
    let paths: Vec<&[u8]> = (0..3).map(|i| c.path(i)).collect();
    assert_eq!(paths, [&b"/a"[..], b"/a/x", b"/b"]);
    assert_eq!(c.bytes(0), None);
    assert_eq!(c.bytes(1), Some(&b"one"[..]));
    assert_eq!(c.file(b"/b"), Some(&b"two"[..]));
    assert_eq!(c.file(b"/a"), None);
    assert_eq!(c.file(b"/nope"), None);
}

#[test]
fn an_entry_is_refused() {
    let mut c = Contents::new(config().with_max_files(1).with_max_dirs(1));
    assert_eq!(c.add_file(b"/", b""), Err(DiskError::Invalid));
    assert_eq!(c.add_dir(b""), Err(DiskError::Invalid));
    assert_eq!(c.add_file(&[b'x'; 80], b""), Err(DiskError::NameTooLong));
    assert_eq!(c.add_file(b"/big", &[0; 9000]), Err(DiskError::NoSpace));
    c.add_file(b"/f", b"").unwrap();
    assert_eq!(c.add_file(b"/f", b""), Err(DiskError::Exists));
    assert_eq!(c.add_file(b"/g", b""), Err(DiskError::NoSpace));
    c.add_dir(b"/d").unwrap();
    assert_eq!(c.add_dir(b"/e"), Err(DiskError::NoSpace));
}

#[test]
#[should_panic(expected = "entry 0 of 0")]
fn a_path_past_the_end() {
    let _path = Contents::new(config()).path(0);
}

#[test]
#[should_panic(expected = "entry 0 of 0")]
fn bytes_past_the_end() {
    let _bytes = Contents::new(config()).bytes(0);
}

#[test]
fn equal_hashed_and_shown_by_what_they_hold() {
    let mut a = Contents::new(config());
    a.add_file(b"/f", b"x").unwrap();
    a.add_dir(b"/d").unwrap();
    let mut b = Contents::new(config().with_max_files(2));
    b.add_dir(b"/d").unwrap();
    b.add_file(b"/f", b"x").unwrap();
    assert_eq!(a, b);
    assert_eq!(hash(&a), hash(&b));
    assert_eq!(format!("{a:?}"), r#"{"/d": "dir", "/f": 1}"#);
    let mut other = a.clone();
    assert_eq!(other, a);
    other.add_file(b"/g", b"").unwrap();
    assert_ne!(other, a);
    let mut changed = Contents::new(config());
    changed.add_file(b"/f", b"y").unwrap();
    changed.add_dir(b"/d").unwrap();
    assert_ne!(changed, a);
    let mut renamed = Contents::new(config());
    renamed.add_file(b"/g", b"x").unwrap();
    renamed.add_dir(b"/d").unwrap();
    assert_ne!(renamed, a);
}

#[test]
fn contents_not_all_durable_are_shown_so() {
    let mut d = crate::utils_tests::disk::disk();
    crate::utils_tests::disk::put(&mut d, 0, b"/f", b"x");
    let c = d.contents();
    assert!(!c.durable());
    assert_eq!(format!("{c:?}"), r#"{"/f": 1} (not all durable)"#);
    let mut durable = Contents::new(config());
    durable.add_file(b"/f", b"x").unwrap();
    assert_ne!(c, durable);
    assert_ne!(hash(&c), hash(&durable));
}

#[test]
fn a_file_as_large_as_a_disk_allows() {
    let mut c = Contents::new(config().with_max_bytes_per_file(4));
    assert_eq!(c.add_file(b"/f", b"abcd"), Ok(()));
    assert_eq!(c.add_file(b"/g", b"abcde"), Err(DiskError::NoSpace));
}
