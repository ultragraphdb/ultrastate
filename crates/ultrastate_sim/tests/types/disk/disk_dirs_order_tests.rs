// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The order in which changes to directories become durable: a change
//! waits for the directories it lies in, for a directory moved above it,
//! and for a replaced directory's own changes. Ported from Longshore's
//! tests of its simulated disk.

use crate::utils_tests::disk::{
    after_every_loss, config, create_write_sync, disk, fail_dir_sync, holds, is_dir, read_all,
    sync_path, DIR, NEW, RW,
};
use ultrastate_sim::{Chooser, Disk, DiskError};

/// Six files and eight directories, paths of at most `max_name_len` bytes.
fn causal(max_name_len: usize) -> Disk {
    Disk::new(
        config()
            .with_max_files(6)
            .with_max_dirs(8)
            .with_max_bytes_per_file(4096)
            .with_max_name_len(max_name_len)
            .with_write_log_entries(8)
            .with_write_log_bytes(4096)
            .with_read_error_sectors(4),
    )
}

fn mkdir(d: &mut Disk, path: &[u8]) {
    d.make_dir(path, 0).unwrap();
}

fn rename(d: &mut Disk, from: &[u8], to: &[u8]) {
    d.rename(from, to, 0).unwrap();
}

/// `/aaaaaaaa/sub` durable, then `/aaaaaaaa` renamed to `/b`.
fn renamed_ancestor() -> Disk {
    let mut d = causal(20);
    mkdir(&mut d, b"/aaaaaaaa");
    sync_path(&mut d, b"/");
    mkdir(&mut d, b"/aaaaaaaa/sub");
    sync_path(&mut d, b"/aaaaaaaa");
    rename(&mut d, b"/aaaaaaaa", b"/b");
    d
}

#[test]
fn rename_ancestor_shorter_then_create_in_durable_subdir_sync_subdir_first() {
    let mut d = renamed_ancestor();
    create_write_sync(&mut d, b"/b/sub/1234567", 0xA1);
    sync_path(&mut d, b"/b/sub");
    sync_path(&mut d, b"/");
    after_every_loss(&d, |d| assert!(holds(d, b"/b/sub/1234567", 0xA1)));
}

#[test]
fn rename_ancestor_shorter_then_mkdir_in_durable_subdir_sync_subdir_first() {
    let mut d = renamed_ancestor();
    mkdir(&mut d, b"/b/sub/1234567");
    sync_path(&mut d, b"/b/sub");
    sync_path(&mut d, b"/");
    after_every_loss(&d, |d| assert!(is_dir(d, b"/b/sub/1234567")));
}

#[test]
fn rename_ancestor_shorter_then_cross_dir_rename_into_durable_subdir() {
    let mut d = causal(20);
    mkdir(&mut d, b"/aaaaaaaa");
    mkdir(&mut d, b"/p");
    sync_path(&mut d, b"/");
    mkdir(&mut d, b"/aaaaaaaa/sub");
    sync_path(&mut d, b"/aaaaaaaa");
    create_write_sync(&mut d, b"/p/1234567", 0xB2);
    sync_path(&mut d, b"/p");
    rename(&mut d, b"/aaaaaaaa", b"/b");
    rename(&mut d, b"/p/1234567", b"/b/sub/1234567");
    sync_path(&mut d, b"/b/sub");
    sync_path(&mut d, b"/p");
    sync_path(&mut d, b"/");
    after_every_loss(&d, |d| assert!(holds(d, b"/b/sub/1234567", 0xB2)));
}

#[test]
fn rename_child_out_of_dst_then_replace_dst_with_open_dir_sync() {
    let mut d = causal(64);
    mkdir(&mut d, b"/dst");
    mkdir(&mut d, b"/x");
    sync_path(&mut d, b"/");
    create_write_sync(&mut d, b"/dst/child", 0xC3);
    sync_path(&mut d, b"/dst");
    d.open(0, b"/dst", DIR, 0).unwrap();
    rename(&mut d, b"/dst/child", b"/saved");
    rename(&mut d, b"/x", b"/dst");
    sync_path(&mut d, b"/");
    d.sync(0, 0, &mut Chooser::seeded(0)).unwrap();
    d.close(0, 0).unwrap();
    after_every_loss(&d, |d| {
        assert!(holds(d, b"/saved", 0xC3));
        assert!(is_dir(d, b"/dst"));
    });
}

#[test]
fn nested_subdir_child_moved_out_before_dst_replaced_survives_power_loss() {
    let mut d = causal(64);
    mkdir(&mut d, b"/dst");
    mkdir(&mut d, b"/x");
    sync_path(&mut d, b"/");
    mkdir(&mut d, b"/dst/sub");
    sync_path(&mut d, b"/dst");
    create_write_sync(&mut d, b"/dst/sub/child", 0xD4);
    sync_path(&mut d, b"/dst/sub");
    d.open(0, b"/dst", DIR, 0).unwrap();
    d.open(1, b"/dst/sub", DIR, 0).unwrap();
    rename(&mut d, b"/dst/sub/child", b"/saved");
    rename(&mut d, b"/dst/sub", b"/out_sub");
    rename(&mut d, b"/x", b"/dst");
    sync_path(&mut d, b"/");
    d.sync(0, 0, &mut Chooser::seeded(0)).unwrap();
    d.sync(1, 0, &mut Chooser::seeded(0)).unwrap();
    d.close(0, 0).unwrap();
    d.close(1, 0).unwrap();
    after_every_loss(&d, |d| {
        assert!(holds(d, b"/saved", 0xD4));
        assert!(is_dir(d, b"/out_sub"));
        assert!(is_dir(d, b"/dst"));
    });
}

#[test]
fn poisoned_unrelated_dir_rename_does_not_block_later_moved_subdir_sync() {
    let mut d = causal(64);
    mkdir(&mut d, b"/a");
    mkdir(&mut d, b"/other");
    sync_path(&mut d, b"/");
    rename(&mut d, b"/a", b"/b");
    fail_dir_sync(&mut d, b"/");
    create_write_sync(&mut d, b"/other/f", 0xE5);
    rename(&mut d, b"/other", b"/b/other");
    sync_path(&mut d, b"/b/other");
    // The unsynced move of `/other` is kept or lost; kept, it lands under
    // `/a`, whose rename to `/b` never became durable. Either way the file
    // survives: the poisoned rename blocks nothing.
    let (mut stayed, mut moved) = (false, false);
    after_every_loss(&d, |d| {
        let here = holds(d, b"/other/f", 0xE5);
        let there = holds(d, b"/a/other/f", 0xE5);
        assert!(here != there);
        stayed |= here;
        moved |= there;
    });
    assert!(stayed && moved);
}

#[test]
fn move_durable_subtree_then_move_out_and_lengthen_ancestor_preserves_saved() {
    let mut d = causal(22);
    mkdir(&mut d, b"/y");
    mkdir(&mut d, b"/z");
    sync_path(&mut d, b"/");
    mkdir(&mut d, b"/z/leaf");
    sync_path(&mut d, b"/z");
    create_write_sync(&mut d, b"/z/leaf/123456789", 0xF1);
    sync_path(&mut d, b"/z/leaf");
    rename(&mut d, b"/z", b"/y/z");
    rename(&mut d, b"/y/z/leaf/123456789", b"/saved");
    rename(&mut d, b"/y", b"/long_dir_name");
    sync_path(&mut d, b"/");
    sync_path(&mut d, b"/long_dir_name");
    sync_path(&mut d, b"/long_dir_name/z/leaf");
    after_every_loss(&d, |d| assert!(holds(d, b"/saved", 0xF1)));
}

#[test]
fn move_durable_other_then_create_and_move_out_before_lengthening_ancestor() {
    let mut d = causal(28);
    mkdir(&mut d, b"/d");
    mkdir(&mut d, b"/other");
    sync_path(&mut d, b"/");
    mkdir(&mut d, b"/other/sub");
    sync_path(&mut d, b"/other");
    rename(&mut d, b"/other", b"/d/other");
    create_write_sync(&mut d, b"/d/other/sub/1234567890123", 0xF2);
    rename(&mut d, b"/d/other/sub/1234567890123", b"/saved");
    rename(&mut d, b"/d", b"/longdir");
    sync_path(&mut d, b"/");
    sync_path(&mut d, b"/longdir");
    sync_path(&mut d, b"/longdir/other/sub");
    after_every_loss(&d, |d| assert!(holds(d, b"/saved", 0xF2)));
}

#[test]
fn deep_durable_hierarchy_move_out_before_lengthening_ancestor_exceeds_j_steps() {
    let mut d = causal(32);
    mkdir(&mut d, b"/d");
    mkdir(&mut d, b"/other");
    sync_path(&mut d, b"/");
    let levels: [&[u8]; 4] = [
        b"/other/a",
        b"/other/a/b",
        b"/other/a/b/c",
        b"/other/a/b/c/d",
    ];
    let mut parent: &[u8] = b"/other";
    for level in levels {
        mkdir(&mut d, level);
        sync_path(&mut d, parent);
        parent = level;
    }
    create_write_sync(&mut d, b"/other/a/b/c/d/1234567890123", 0xF3);
    sync_path(&mut d, b"/other/a/b/c/d");
    rename(&mut d, b"/other", b"/d/other");
    rename(&mut d, b"/d/other/a/b/c/d/1234567890123", b"/saved");
    rename(&mut d, b"/d", b"/longdir");
    sync_path(&mut d, b"/");
    sync_path(&mut d, b"/longdir");
    sync_path(&mut d, b"/longdir/other/a/b/c/d");
    after_every_loss(&d, |d| assert!(holds(d, b"/saved", 0xF3)));
}

#[test]
fn a_dot_names_the_directory_it_is_in() {
    let mut d = disk();
    mkdir(&mut d, b"/d");
    sync_path(&mut d, b".");
    sync_path(&mut d, b"/d/.");
    d.open(0, b"./d/./f", NEW, 0).unwrap();
    d.close(0, 0).unwrap();
    d.open(0, b"/d/f", RW, 0).unwrap();
    d.close(0, 0).unwrap();
}

#[test]
fn open_file_survives_unlink_and_rename_and_cross_dir_rename_sync() {
    let mut d = disk();
    mkdir(&mut d, b"/d1");
    mkdir(&mut d, b"/d2");
    sync_path(&mut d, b"/");
    d.open(0, b"/d1/f", NEW, 0).unwrap();
    let q = &mut Chooser::seeded(0);
    assert_eq!(d.write(0, 0, b"alive", 0, q), Ok(5));
    d.sync(0, 0, q).unwrap();
    sync_path(&mut d, b"/d1");
    let reads_alive = |open: &mut Disk| {
        let mut buf = [0; 5];
        assert_eq!(open.read(0, 0, &mut buf, 0, &mut Chooser::seeded(0)), Ok(5));
        assert_eq!(&buf, b"alive");
    };
    rename(&mut d, b"/d1/f", b"/d2/g");
    reads_alive(&mut d);
    d.remove(b"/d2/g", 0).unwrap();
    assert_eq!(d.status(b"/d2/g", 0), Err(DiskError::NotFound));
    reads_alive(&mut d);
    d.close(0, 0).unwrap();
    sync_path(&mut d, b"/d1");
    sync_path(&mut d, b"/d2");
    after_every_loss(&d, |d| {
        assert_eq!(d.status(b"/d1/f", 0), Err(DiskError::NotFound));
    });
}

#[test]
fn dir_sync_fail_poisoning_sibling_does_not_block_later_synced_sibling() {
    let mut d = disk();
    d.open(0, b"/f1", NEW, 0).unwrap();
    d.close(0, 0).unwrap();
    fail_dir_sync(&mut d, b"/");
    d.open(0, b"/f2", NEW, 0).unwrap();
    assert_eq!(d.write(0, 0, &[0x42; 5], 0, &mut Chooser::seeded(0)), Ok(5));
    d.sync(0, 0, &mut Chooser::seeded(0)).unwrap();
    d.close(0, 0).unwrap();
    sync_path(&mut d, b"/");
    fail_dir_sync(&mut d, b"/");
    after_every_loss(&d, |d| {
        assert_eq!(d.status(b"/f1", 0), Err(DiskError::NotFound));
        assert_eq!(read_all(d, b"/f2").unwrap(), [0x42; 5]);
    });
}
