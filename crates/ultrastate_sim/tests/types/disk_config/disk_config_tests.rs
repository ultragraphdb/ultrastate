// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The sizes a disk is built with.

use ultrastate_sim::{Disk, DiskConfig};

#[test]
fn each_size_is_set_and_read() {
    let c = DiskConfig::BASE
        .with_max_files(1)
        .with_max_dirs(2)
        .with_max_bytes_per_file(3)
        .with_max_name_len(4)
        .with_write_log_entries(5)
        .with_write_log_bytes(6)
        .with_dir_log_entries(7)
        .with_read_error_sectors(8)
        .with_sector_size(4096)
        .with_handles(9)
        .with_placed_faults(10)
        .with_check_digests(true);
    assert_eq!(
        (c.max_files(), c.max_dirs(), c.max_bytes_per_file()),
        (1, 2, 3)
    );
    assert_eq!(
        (c.max_name_len(), c.write_log_entries(), c.write_log_bytes()),
        (4, 5, 6)
    );
    assert_eq!(
        (c.dir_log_entries(), c.read_error_sectors(), c.sector_size()),
        (7, 8, 4096)
    );
    assert_eq!(
        (c.handles(), c.placed_faults(), c.check_digests()),
        (9, 10, true)
    );
    let _disk = Disk::new(c);
}

#[test]
fn the_list_of_directory_changes_follows_the_tables() {
    assert_eq!(DiskConfig::default(), DiskConfig::BASE);
    assert_eq!(DiskConfig::BASE.dir_log_entries(), 64);
    let c = DiskConfig::BASE.with_max_files(20).with_max_dirs(3);
    assert_eq!(c.dir_log_entries(), 96);
    let huge = DiskConfig::BASE
        .with_max_files(u32::MAX)
        .with_max_dirs(u32::MAX);
    assert_eq!(huge.dir_log_entries(), u32::MAX);
}

#[test]
#[should_panic(expected = "larger than memory")]
fn tables_too_large_are_refused() {
    let _disk = Disk::new(
        DiskConfig::BASE
            .with_max_files(2)
            .with_max_bytes_per_file(usize::MAX),
    );
}

#[test]
#[should_panic(expected = "too long")]
fn a_path_too_long_is_refused() {
    let _disk = Disk::new(DiskConfig::BASE.with_max_name_len(70_000));
}

#[test]
#[should_panic(expected = "too long")]
fn a_file_too_long_is_refused() {
    let _disk = Disk::new(DiskConfig::BASE.with_max_bytes_per_file(1 << 33));
}

#[test]
#[should_panic(expected = "room for one")]
fn no_room_for_a_directory_change_is_refused() {
    let _disk = Disk::new(DiskConfig::BASE.with_dir_log_entries(0));
}
