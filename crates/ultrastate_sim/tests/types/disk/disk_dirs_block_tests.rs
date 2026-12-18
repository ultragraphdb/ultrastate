// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Which changes to directories wait for earlier ones, and how a change
//! made durable rewrites the durable names: each test pins one rule by a
//! case where the rule alone decides what a power loss keeps.

use crate::utils_tests::disk::{
    after_every_loss, config, create_empty, disk, fail_dir_sync, is_dir, put_durable, sync_path,
};
use ultrastate_sim::{Disk, DiskError};

/// Whether `path` names a file or directory.
fn exists(d: &mut Disk, path: &[u8]) -> bool {
    d.status(path, 0).is_ok()
}

/// A disk whose list of directory changes holds `room` changes, with the
/// durable directories `dirs`, made in order: the first is inode 1.
fn with_dirs(room: u32, dirs: &[&[u8]]) -> Disk {
    let mut d = Disk::new(config().with_dir_log_entries(room));
    for dir in dirs {
        d.make_dir(dir, 0).unwrap();
        sync_path(&mut d, dir);
        sync_path(&mut d, b"/");
    }
    d
}

/// Sync `dir`, then make the file `next`: whether the sync settled a
/// change, so that the list, full before, had room for the new one.
fn sync_settles(d: &mut Disk, dir: &[u8], next: &[u8]) -> bool {
    let before = d.forced_dir_changes();
    sync_path(d, dir);
    create_empty(d, next);
    d.forced_dir_changes() == before
}

#[test]
fn a_synced_change_stays_listed_while_its_directory_has_no_durable_name() {
    let mut d = with_dirs(2, &[]);
    d.make_dir(b"/n", 0).unwrap();
    fail_dir_sync(&mut d, b"/");
    create_empty(&mut d, b"/n/f");
    create_empty(&mut d, b"/n/g");
    assert_eq!(d.forced_dir_changes(), 1);
    assert!(!sync_settles(&mut d, b"/n", b"/n/h"));
}

#[test]
fn a_change_with_another_name_in_the_same_directory_does_not_wait() {
    let mut d = with_dirs(2, &[b"/d", b"/e"]);
    put_durable(&mut d, b"/d/x", b"x");
    d.rename(b"/d/x", b"/e/x", 0).unwrap();
    create_empty(&mut d, b"/d/y");
    assert!(sync_settles(&mut d, b"/d", b"/d/z"));
}

#[test]
fn a_change_outside_a_new_directory_does_not_wait_for_it() {
    let mut d = with_dirs(2, &[b"/d", b"/p"]);
    d.make_dir(b"/m", 0).unwrap();
    create_empty(&mut d, b"/p/f");
    assert!(sync_settles(&mut d, b"/p", b"/p/g"));
}

#[test]
fn a_change_outside_a_moved_directory_does_not_wait_for_it() {
    let mut d = with_dirs(3, &[b"/d", b"/p", b"/e"]);
    d.make_dir(b"/d/z", 0).unwrap();
    d.rename(b"/d", b"/e/d", 0).unwrap();
    create_empty(&mut d, b"/p/f");
    assert!(sync_settles(&mut d, b"/p", b"/p/g"));
}

#[test]
fn a_rename_inside_a_moved_directory_does_not_hold_up_others() {
    let mut d = with_dirs(3, &[b"/d", b"/p", b"/e"]);
    put_durable(&mut d, b"/d/z1", b"z");
    d.rename(b"/d/z1", b"/d/z2", 0).unwrap();
    d.rename(b"/d", b"/e/d", 0).unwrap();
    create_empty(&mut d, b"/p/f");
    assert!(sync_settles(&mut d, b"/p", b"/p/g"));
}

#[test]
fn a_name_as_long_as_the_disk_allows_becomes_durable() {
    let mut d = disk();
    let mut path = vec![b'/'];
    path.extend([b'x'; 63]);
    put_durable(&mut d, &path, b"x");
    after_every_loss(&d, |after| assert!(exists(after, &path)));
}

#[test]
fn a_moved_directory_keeps_a_child_whose_name_just_fits() {
    let mut d = with_dirs(16, &[b"/a"]);
    let mut child = b"/a/".to_vec();
    child.extend([b'x'; 61]);
    put_durable(&mut d, &child, b"x");
    d.rename(b"/a", b"/b", 0).unwrap();
    sync_path(&mut d, b"/");
    child[1] = b'b';
    after_every_loss(&d, |after| assert!(exists(after, &child)));
}

#[test]
fn a_directory_is_never_durably_moved_under_itself() {
    let mut d = with_dirs(16, &[b"/a", b"/a/c"]);
    d.rename(b"/a/c", b"/c", 0).unwrap();
    d.rename(b"/a", b"/c/x", 0).unwrap();
    after_every_loss(&d, |after| {
        assert!(is_dir(after, b"/a") || is_dir(after, b"/c/x"));
    });
}

#[test]
fn a_file_made_over_a_directory_drops_only_the_names_under_it() {
    let mut d = with_dirs(16, &[b"/d", b"/e"]);
    put_durable(&mut d, b"/d/x", b"x");
    put_durable(&mut d, b"/e/y", b"y");
    d.remove(b"/d/x", 0).unwrap();
    d.rename(b"/d", b"/g", 0).unwrap();
    create_empty(&mut d, b"/d");
    let mut replaced = 0;
    after_every_loss(&d, |after| {
        assert!(exists(after, b"/e/y"));
        if exists(after, b"/d") && !is_dir(after, b"/d") {
            replaced += 1;
            assert_eq!(
                after.status(b"/d/x", 0).map(|_| ()),
                Err(DiskError::NotFound)
            );
        }
    });
    assert!(replaced > 0);
}
