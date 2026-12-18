// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Changes to directories after a failed sync, a full list of them, and the
//! files and directories that become free when a durable name is replaced.
//! Ported from Longshore's tests of its simulated disk.

use crate::utils_tests::disk::{
    after_every_loss, after_seeded_losses, config, create_empty, create_write_sync, fail_dir_sync,
    holds, is_dir, ping_pong, sync_path, DIR, NEW, RW,
};
use ultrastate_sim::{Disk, DiskConfig, DiskError};

/// Sixteen files and eight directories of 64 KiB, paths of 128 bytes.
const ROOMY: DiskConfig = config()
    .with_max_files(16)
    .with_max_dirs(8)
    .with_max_bytes_per_file(64 * 1024)
    .with_max_name_len(128)
    .with_write_log_entries(16)
    .with_write_log_bytes(16 * 1024)
    .with_read_error_sectors(16);

/// Eight files and four directories: a list of 64 directory changes.
const SMALL: DiskConfig = config()
    .with_max_files(8)
    .with_max_dirs(4)
    .with_max_bytes_per_file(16 * 1024)
    .with_max_name_len(128)
    .with_write_log_entries(16)
    .with_write_log_bytes(16 * 1024)
    .with_read_error_sectors(8);

/// Room for two files and `max_dirs` directories.
fn two_files(max_dirs: u32) -> Disk {
    Disk::new(
        config()
            .with_max_files(2)
            .with_max_dirs(max_dirs)
            .with_max_bytes_per_file(4096)
            .with_max_name_len(64)
            .with_write_log_entries(8)
            .with_write_log_bytes(4096)
            .with_read_error_sectors(4),
    )
}

fn missing(d: &mut Disk, path: &[u8]) -> bool {
    d.open(1, path, RW, 0) == Err(DiskError::NotFound)
}

#[test]
fn poisoned_unlink_then_recreate_file_and_sync_survives_power_loss() {
    for (before, after) in [(false, false), (false, true), (true, false)] {
        let mut d = Disk::new(ROOMY);
        create_write_sync(&mut d, b"/x", 0xAA);
        sync_path(&mut d, b"/");
        d.remove(b"/x", 0).unwrap();
        fail_dir_sync(&mut d, b"/");
        create_write_sync(&mut d, b"/x", 0xBB);
        if before {
            create_write_sync(&mut d, b"/p0", 0x11);
            ping_pong(&mut d, 80, b"/p0", b"/p1");
        }
        sync_path(&mut d, b"/");
        if after {
            create_write_sync(&mut d, b"/p0", 0x11);
            ping_pong(&mut d, 80, b"/p0", b"/p1");
        }
        after_seeded_losses(&d, |d| assert!(holds(d, b"/x", 0xBB)));
    }
}

#[test]
fn poisoned_rename_then_recreate_file_and_sync_survives_power_loss() {
    let mut d = Disk::new(ROOMY);
    create_write_sync(&mut d, b"/x", 0xAA);
    sync_path(&mut d, b"/");
    d.rename(b"/x", b"/y", 0).unwrap();
    fail_dir_sync(&mut d, b"/");
    create_write_sync(&mut d, b"/x", 0xBB);
    sync_path(&mut d, b"/");
    after_every_loss(&d, |d| {
        assert!(holds(d, b"/x", 0xBB));
        assert!(missing(d, b"/y"));
    });
}

#[test]
fn poisoned_unlink_then_mkdir_survives() {
    let mut d = Disk::new(ROOMY);
    create_write_sync(&mut d, b"/x", 0xAA);
    sync_path(&mut d, b"/");
    d.remove(b"/x", 0).unwrap();
    fail_dir_sync(&mut d, b"/");
    d.make_dir(b"/x", 0).unwrap();
    sync_path(&mut d, b"/");
    after_every_loss(&d, |d| assert!(is_dir(d, b"/x")));
}

#[test]
fn poisoned_rename_of_a_full_directory_then_a_file_of_its_name_survives() {
    let mut d = Disk::new(ROOMY);
    d.make_dir(b"/d", 0).unwrap();
    sync_path(&mut d, b"/");
    create_write_sync(&mut d, b"/d/f", 0xCC);
    sync_path(&mut d, b"/d");
    d.rename(b"/d", b"/z", 0).unwrap();
    fail_dir_sync(&mut d, b"/");
    create_write_sync(&mut d, b"/d", 0xDD);
    sync_path(&mut d, b"/");
    after_every_loss(&d, |d| {
        assert!(holds(d, b"/d", 0xDD));
        assert!(missing(d, b"/d/f"));
        assert_eq!(d.open(1, b"/d/f", NEW, 0), Err(DiskError::NotDirectory));
        assert_eq!(d.open(1, b"/z", DIR, 0), Err(DiskError::NotFound));
    });
}

#[test]
fn poisoned_rename_of_a_full_directory_then_its_child_in_its_place_survives() {
    let mut d = Disk::new(ROOMY);
    d.make_dir(b"/d", 0).unwrap();
    sync_path(&mut d, b"/");
    d.make_dir(b"/d/sub", 0).unwrap();
    create_write_sync(&mut d, b"/d/other", 0x11);
    sync_path(&mut d, b"/d");
    create_write_sync(&mut d, b"/d/sub/f", 0xEE);
    sync_path(&mut d, b"/d/sub");
    d.rename(b"/d", b"/z", 0).unwrap();
    fail_dir_sync(&mut d, b"/");
    d.rename(b"/z/sub", b"/d", 0).unwrap();
    sync_path(&mut d, b"/");
    sync_path(&mut d, b"/z");
    after_every_loss(&d, |d| {
        assert!(holds(d, b"/d/f", 0xEE));
        assert!(missing(d, b"/d/other"));
    });
}

#[test]
fn a_full_list_drops_a_poisoned_unlink_and_a_rename_frees_the_replaced_file() {
    let mut d = two_files(1);
    create_write_sync(&mut d, b"/a", 0xAA);
    sync_path(&mut d, b"/");
    d.remove(b"/a", 0).unwrap();
    fail_dir_sync(&mut d, b"/");
    create_write_sync(&mut d, b"/b", 0xBB);
    sync_path(&mut d, b"/");
    ping_pong(&mut d, 80, b"/b", b"/a");
    assert!(d.forced_dir_changes() > 0);
    create_empty(&mut d, b"/c");
}

#[test]
fn a_sync_of_a_directory_frees_the_replaced_file() {
    let mut d = two_files(3);
    d.make_dir(b"/d1", 0).unwrap();
    d.make_dir(b"/d2", 0).unwrap();
    sync_path(&mut d, b"/");
    d.make_dir(b"/d1/t", 0).unwrap();
    create_write_sync(&mut d, b"/d1/a", 0xAA);
    sync_path(&mut d, b"/d1");
    d.remove(b"/d1/a", 0).unwrap();
    fail_dir_sync(&mut d, b"/d1");
    create_write_sync(&mut d, b"/d2/b", 0xBB);
    sync_path(&mut d, b"/d2");
    ping_pong(&mut d, 64, b"/d1/t", b"/d1/a");
    assert!(d.forced_dir_changes() > 0);
    sync_path(&mut d, b"/d1");
    create_empty(&mut d, b"/d2/c");
}

#[test]
fn a_full_list_makes_a_create_durable_and_frees_the_file_it_replaced() {
    let mut d = two_files(1);
    create_write_sync(&mut d, b"/a", 0xAA);
    sync_path(&mut d, b"/");
    d.remove(b"/a", 0).unwrap();
    fail_dir_sync(&mut d, b"/");
    create_write_sync(&mut d, b"/a", 0xBB);
    ping_pong(&mut d, 70, b"/a", b"/p0");
    assert!(d.forced_dir_changes() > 0);
    create_empty(&mut d, b"/c");
}

#[test]
fn root_dir_log_overflow_keeps_synced_entries() {
    let mut d = Disk::new(SMALL);
    create_write_sync(&mut d, b"/keep", 0x21);
    create_empty(&mut d, b"/tmp_u");
    d.remove(b"/tmp_u", 0).unwrap();
    create_write_sync(&mut d, b"/m0", 0x33);
    ping_pong(&mut d, 70, b"/m0", b"/m1");
    d.rename(b"/m0", b"/moved_final", 0).unwrap();
    create_write_sync(&mut d, b"/target", 0x44);
    create_empty(&mut d, b"/ephem");
    d.remove(b"/ephem", 0).unwrap();
    sync_path(&mut d, b"/");
    assert!(d.forced_dir_changes() > 0);
    after_seeded_losses(&d, |d| {
        assert!(holds(d, b"/keep", 0x21));
        assert!(holds(d, b"/moved_final", 0x33));
        assert!(holds(d, b"/target", 0x44));
        assert!(missing(d, b"/tmp_u"));
        assert!(missing(d, b"/ephem"));
    });
}

#[test]
fn cross_dir_rename_of_poisoned_nonempty_dir() {
    let mut d = Disk::new(SMALL);
    d.make_dir(b"/d1", 0).unwrap();
    d.make_dir(b"/d2", 0).unwrap();
    sync_path(&mut d, b"/");
    d.make_dir(b"/d1/sub", 0).unwrap();
    sync_path(&mut d, b"/d1");
    create_write_sync(&mut d, b"/d1/sub/keep", 0x55);
    sync_path(&mut d, b"/d1/sub");
    create_empty(&mut d, b"/d1/sub/lost");
    fail_dir_sync(&mut d, b"/d1/sub");
    create_empty(&mut d, b"/d1/p0");
    ping_pong(&mut d, 70, b"/d1/p0", b"/d1/p1");
    d.rename(b"/d1/sub", b"/d2/sub", 0).unwrap();
    sync_path(&mut d, b"/d1");
    sync_path(&mut d, b"/d2");
    after_seeded_losses(&d, |d| {
        assert!(holds(d, b"/d2/sub/keep", 0x55));
        assert!(missing(d, b"/d2/sub/lost"));
        assert_eq!(d.open(1, b"/d1/sub", DIR, 0), Err(DiskError::NotFound));
    });
}

#[test]
fn recreate_same_name_after_poisoned_create_survives_later_dir_sync_fail() {
    let mut d = Disk::new(ROOMY);
    create_write_sync(&mut d, b"/x", 0xAA);
    fail_dir_sync(&mut d, b"/");
    d.remove(b"/x", 0).unwrap();
    create_write_sync(&mut d, b"/x", 0xBB);
    sync_path(&mut d, b"/");
    fail_dir_sync(&mut d, b"/");
    after_every_loss(&d, |d| assert!(holds(d, b"/x", 0xBB)));
}

#[test]
fn synced_child_in_unsynced_dir_survives_later_child_dir_sync_fail() {
    let mut d = Disk::new(ROOMY);
    d.make_dir(b"/d1", 0).unwrap();
    create_write_sync(&mut d, b"/d1/keep", 0xCC);
    sync_path(&mut d, b"/d1");
    create_empty(&mut d, b"/d1/drop");
    fail_dir_sync(&mut d, b"/d1");
    sync_path(&mut d, b"/");
    after_every_loss(&d, |d| {
        assert!(holds(d, b"/d1/keep", 0xCC));
        assert!(missing(d, b"/d1/drop"));
    });
}

#[test]
fn synced_cross_dir_rename_survives_both_dirs_failing() {
    let mut d = Disk::new(ROOMY);
    d.make_dir(b"/d1", 0).unwrap();
    sync_path(&mut d, b"/");
    create_write_sync(&mut d, b"/d1/f", 0xDD);
    sync_path(&mut d, b"/d1");
    d.make_dir(b"/d2", 0).unwrap();
    d.rename(b"/d1/f", b"/d2/f", 0).unwrap();
    sync_path(&mut d, b"/d1");
    sync_path(&mut d, b"/d2");
    fail_dir_sync(&mut d, b"/d1");
    fail_dir_sync(&mut d, b"/d2");
    sync_path(&mut d, b"/");
    after_every_loss(&d, |d| {
        assert!(holds(d, b"/d2/f", 0xDD));
        assert!(missing(d, b"/d1/f"));
    });
}

#[test]
fn asymmetric_sync_fail_poisons_only_unsynced_dir() {
    let mut d = Disk::new(ROOMY);
    d.make_dir(b"/d1", 0).unwrap();
    d.make_dir(b"/d2", 0).unwrap();
    sync_path(&mut d, b"/");
    create_write_sync(&mut d, b"/d1/f1", 0xE1);
    create_write_sync(&mut d, b"/d1/f2", 0xE2);
    sync_path(&mut d, b"/d1");
    d.rename(b"/d1/f1", b"/d2/f1", 0).unwrap();
    sync_path(&mut d, b"/d1");
    fail_dir_sync(&mut d, b"/d1");
    sync_path(&mut d, b"/d2");
    d.rename(b"/d1/f2", b"/d2/f2", 0).unwrap();
    sync_path(&mut d, b"/d1");
    fail_dir_sync(&mut d, b"/d2");
    after_every_loss(&d, |d| {
        assert!(holds(d, b"/d2/f1", 0xE1));
        assert!(missing(d, b"/d1/f1"));
        assert!(missing(d, b"/d2/f2"));
        assert!(holds(d, b"/d1/f2", 0xE2));
    });
}
