// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A directory renamed so that a durable name under it would grow too
//! long: the name goes with what it named, and frees its room. Ported from
//! Longshore's tests of its simulated disk.

use crate::utils_tests::disk::{
    after_every_loss, after_seeded_losses, config, create_write_sync, fail_dir_sync, holds, is_dir,
    ping_pong, sync_path, DIR, NEW, RW,
};
use ultrastate_sim::{Disk, DiskError};

/// Paths of at most `max_name_len` bytes, `max_files` files, four
/// directories.
fn short_names(max_name_len: usize, max_files: u32) -> Disk {
    Disk::new(
        config()
            .with_max_files(max_files)
            .with_max_dirs(4)
            .with_max_bytes_per_file(4096)
            .with_max_name_len(max_name_len)
            .with_write_log_entries(8)
            .with_write_log_bytes(4096)
            .with_read_error_sectors(4),
    )
}

/// Whether a file `path` can be created, and is closed again.
fn creates(d: &mut Disk, path: &[u8]) -> bool {
    d.open(1, path, NEW, 0).is_ok() && d.close(1, 0).is_ok()
}

/// `/d` durable, holding the durable file `child` of `byte`s.
fn durable_child(max_files: u32, child: &[u8], byte: u8) -> Disk {
    let mut d = short_names(16, max_files);
    d.make_dir(b"/d", 0).unwrap();
    sync_path(&mut d, b"/");
    create_write_sync(&mut d, child, byte);
    sync_path(&mut d, b"/d");
    d
}

#[test]
fn zero_fault_unlink_long_child_then_rename_dir_and_sync_survives_power_loss() {
    let mut d = durable_child(1, b"/d/1234567890123", 0xAA);
    d.remove(b"/d/1234567890123", 0).unwrap();
    d.rename(b"/d", b"/longdir", 0).unwrap();
    sync_path(&mut d, b"/");
    sync_path(&mut d, b"/longdir");
    after_every_loss(&d, |d| {
        assert!(is_dir(d, b"/longdir"));
        assert_eq!(
            d.open(1, b"/longdir/1234567890123", RW, 0),
            Err(DiskError::NameTooLong)
        );
        assert_eq!(d.open(1, b"/d", DIR, 0), Err(DiskError::NotFound));
        assert!(creates(d, b"/longdir/new"));
    });
}

#[test]
fn zero_fault_rename_long_child_out_then_rename_dir_and_sync_survives_power_loss() {
    let mut d = durable_child(4, b"/d/1234567890123", 0xBB);
    d.rename(b"/d/1234567890123", b"/f", 0).unwrap();
    d.rename(b"/d", b"/longdir", 0).unwrap();
    sync_path(&mut d, b"/");
    sync_path(&mut d, b"/longdir");
    after_every_loss(&d, |d| {
        assert!(is_dir(d, b"/longdir"));
        assert!(holds(d, b"/f", 0xBB));
    });
}

/// `/d/sub` durable, holding the durable file `/d/sub/12345678901`.
fn nested(byte: u8) -> Disk {
    let mut d = short_names(18, 4);
    d.make_dir(b"/d", 0).unwrap();
    sync_path(&mut d, b"/");
    d.make_dir(b"/d/sub", 0).unwrap();
    sync_path(&mut d, b"/d");
    create_write_sync(&mut d, b"/d/sub/12345678901", byte);
    sync_path(&mut d, b"/d/sub");
    d
}

#[test]
fn zero_fault_nested_subdir_long_child_unlink_then_rename_dir_survives() {
    let mut d = nested(0xCC);
    d.remove(b"/d/sub/12345678901", 0).unwrap();
    d.rename(b"/d", b"/longdir", 0).unwrap();
    sync_path(&mut d, b"/");
    sync_path(&mut d, b"/longdir/sub");
    after_every_loss(&d, |d| assert!(is_dir(d, b"/longdir/sub")));
}

#[test]
fn zero_fault_nested_subdir_long_child_moved_out_then_rename_dir_survives() {
    let mut d = nested(0xDD);
    d.rename(b"/d/sub/12345678901", b"/f", 0).unwrap();
    d.rename(b"/d", b"/longdir", 0).unwrap();
    sync_path(&mut d, b"/");
    sync_path(&mut d, b"/longdir/sub");
    after_every_loss(&d, |d| {
        assert!(is_dir(d, b"/longdir/sub"));
        assert!(holds(d, b"/f", 0xDD));
    });
}

#[test]
fn poisoned_unlink_long_child_then_rename_dir_and_sync_root_survives() {
    let mut d = short_names(16, 2);
    d.make_dir(b"/d", 0).unwrap();
    sync_path(&mut d, b"/");
    create_write_sync(&mut d, b"/d/keep", 0xAB);
    create_write_sync(&mut d, b"/d/1234567890123", 0xEE);
    sync_path(&mut d, b"/d");
    d.remove(b"/d/1234567890123", 0).unwrap();
    fail_dir_sync(&mut d, b"/d");
    d.rename(b"/d", b"/longdir", 0).unwrap();
    sync_path(&mut d, b"/");
    after_every_loss(&d, |d| {
        assert!(is_dir(d, b"/longdir"));
        assert!(holds(d, b"/longdir/keep", 0xAB));
        assert!(creates(d, b"/new"));
    });
}

#[test]
fn unsynced_unlink_long_child_then_rename_dir_and_sync_root_survives() {
    let mut d = durable_child(1, b"/d/1234567890123", 0xEF);
    d.remove(b"/d/1234567890123", 0).unwrap();
    d.rename(b"/d", b"/longdir", 0).unwrap();
    sync_path(&mut d, b"/");
    after_every_loss(&d, |d| {
        assert!(is_dir(d, b"/longdir"));
        assert!(creates(d, b"/new"));
    });
}

#[test]
fn evict_one_dir_change_else_branch_reclaims_parent_dir_inode() {
    let mut d = Disk::new(
        config()
            .with_max_files(1)
            .with_max_dirs(2)
            .with_max_bytes_per_file(4096)
            .with_max_name_len(64)
            .with_write_log_entries(8)
            .with_write_log_bytes(4096)
            .with_read_error_sectors(4),
    );
    d.make_dir(b"/d1", 0).unwrap();
    d.make_dir(b"/d2", 0).unwrap();
    sync_path(&mut d, b"/");
    create_write_sync(&mut d, b"/d1/f", 0xAA);
    sync_path(&mut d, b"/d1");
    d.remove(b"/d1/f", 0).unwrap();
    fail_dir_sync(&mut d, b"/d1");
    d.rename(b"/d2", b"/d1", 0).unwrap();
    sync_path(&mut d, b"/");
    d.rename(b"/d1", b"/z", 0).unwrap();
    fail_dir_sync(&mut d, b"/");
    ping_pong(&mut d, 70, b"/z", b"/d1");
    assert!(d.forced_dir_changes() > 0);
    d.make_dir(b"/extra", 0).unwrap();
    assert!(creates(&mut d, b"/file1"));
    after_seeded_losses(&d, |d| assert!(d.is_durable()));
}
