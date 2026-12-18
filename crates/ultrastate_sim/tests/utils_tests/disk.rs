// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A small disk, the flags tests open with, every answer to a run, and
//! the steps the tests of directories repeat.

use ultrastate_sim::{Chooser, Disk, DiskConfig, DiskError, DiskFaults, OpenFlags, Script};

/// Open to read and write.
pub const RW: OpenFlags = OpenFlags::NONE.with_read(true).with_write(true);

/// Open to read and write, creating the file.
pub const NEW: OpenFlags = RW.with_create(true);

/// Open a directory.
pub const DIR: OpenFlags = OpenFlags::NONE.with_read(true).with_directory(true);

/// The handle [`read_all`] and [`sync_path`] use.
pub const SPARE: u32 = 7;

/// Eight files, four directories, 8 KiB a file, 512-byte sectors, room for
/// 16 unsynced writes, every kept digest checked.
pub const fn config() -> DiskConfig {
    DiskConfig::BASE
        .with_max_files(8)
        .with_max_dirs(4)
        .with_max_bytes_per_file(8192)
        .with_max_name_len(64)
        .with_write_log_entries(16)
        .with_write_log_bytes(32 * 1024)
        .with_read_error_sectors(8)
        .with_handles(8)
        .with_check_digests(true)
}

/// An empty disk of [`config`].
pub fn disk() -> Disk {
    Disk::new(config())
}

/// A chooser that answers from `list`, with no limit on faults, and 0 past
/// its end, recording every decision.
pub fn answers(list: &[u16]) -> Chooser {
    Chooser::scripted(Script::new(list, u32::MAX).branching(|_, _| 0))
}

/// What `run` returns for every list of answers to the decisions it asks,
/// in order.
///
/// # Panics
///
/// If there are more than 100 000 lists.
pub fn every<R>(mut run: impl FnMut(&mut Chooser) -> R) -> Vec<R> {
    let mut out = Vec::new();
    let mut list: Vec<u16> = Vec::new();
    loop {
        let mut chooser = answers(&list);
        out.push(run(&mut chooser));
        let script = chooser.script().expect("scripted");
        let (asked, given) = (script.asked(), script.given());
        let Some(i) = (0..given.len())
            .rev()
            .find(|&i| given[i] + 1 < asked[i].answers())
        else {
            return out;
        };
        list = given[..i].to_vec();
        list.push(given[i] + 1);
        assert!(out.len() < 100_000, "too many answers");
    }
}

/// What a read of `path` shows, whole.
///
/// # Errors
///
/// As [`Disk::open`] and [`Disk::read`].
pub fn read_all(disk: &mut Disk, path: &[u8]) -> Result<Vec<u8>, DiskError> {
    let size = disk.status(path, 0)?.size() as usize;
    disk.open(SPARE, path, RW, 0)?;
    let mut bytes = vec![0; size];
    let read = disk.read(SPARE, 0, &mut bytes, 0, &mut Chooser::seeded(0));
    disk.close(SPARE, 0)?;
    bytes.truncate(read?);
    Ok(bytes)
}

/// Create `path` holding `bytes`, unsynced, under handle `handle`, left
/// open.
///
/// # Panics
///
/// If a call fails.
pub fn put(disk: &mut Disk, handle: u32, path: &[u8], bytes: &[u8]) {
    disk.open(handle, path, NEW, 0).expect("open");
    let n = disk
        .write(handle, 0, bytes, 0, &mut Chooser::seeded(0))
        .expect("write");
    assert_eq!(n, bytes.len());
}

/// Sync the file or directory `path`.
///
/// # Panics
///
/// If a call fails.
pub fn sync_path(disk: &mut Disk, path: &[u8]) {
    let is_dir = disk.status(path, 0).expect("status").is_dir();
    let flags = if is_dir { DIR } else { RW };
    disk.open(SPARE, path, flags, 0).expect("open");
    disk.sync(SPARE, 0, &mut Chooser::seeded(0)).expect("sync");
    disk.close(SPARE, 0).expect("close");
}

/// Create `path` holding `bytes`, closed, and durable with its name.
///
/// # Panics
///
/// If a call fails.
pub fn put_durable(disk: &mut Disk, path: &[u8], bytes: &[u8]) {
    put(disk, SPARE - 1, path, bytes);
    disk.close(SPARE - 1, 0).expect("close");
    sync_path(disk, path);
    let parent = match path.iter().rposition(|&b| b == b'/') {
        Some(0) | None => b"/" as &[u8],
        Some(i) => &path[..i],
    };
    sync_path(disk, parent);
}

/// Create `path` under handle 0, write 16 bytes of `byte`, sync and close
/// it; its name is not synced.
///
/// # Panics
///
/// If a call fails.
pub fn create_write_sync(disk: &mut Disk, path: &[u8], byte: u8) {
    put(disk, 0, path, &[byte; 16]);
    disk.sync(0, 0, &mut Chooser::seeded(0)).expect("sync");
    disk.close(0, 0).expect("close");
}

/// Create the empty file `path` and close it.
///
/// # Panics
///
/// If a call fails.
pub fn create_empty(disk: &mut Disk, path: &[u8]) {
    disk.open(0, path, NEW, 0).expect("open");
    disk.close(0, 0).expect("close");
}

/// Sync the directory `path`, and have the sync fail.
///
/// # Panics
///
/// If a call does other than that.
pub fn fail_dir_sync(disk: &mut Disk, path: &[u8]) {
    disk.open(SPARE, path, DIR, 0).expect("open");
    let faults = disk.faults();
    disk.set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
    assert_eq!(
        disk.sync(SPARE, 0, &mut Chooser::seeded(0)),
        Err(DiskError::Io)
    );
    disk.set_faults(faults);
    disk.close(SPARE, 0).expect("close");
}

/// `n` renames back and forth between `a` and `b`, `a` to `b` first.
///
/// # Panics
///
/// If a rename fails.
pub fn ping_pong(disk: &mut Disk, n: u64, a: &[u8], b: &[u8]) {
    for i in 0..n {
        let (from, to) = if i % 2 == 0 { (a, b) } else { (b, a) };
        disk.rename(from, to, 0).expect("rename");
    }
}

/// Whether `path` reads as 16 bytes of `byte`.
pub fn holds(disk: &mut Disk, path: &[u8], byte: u8) -> bool {
    read_all(disk, path).is_ok_and(|bytes| bytes == [byte; 16])
}

/// Whether `path` is a directory.
pub fn is_dir(disk: &mut Disk, path: &[u8]) -> bool {
    disk.status(path, 0).is_ok_and(|s| s.is_dir())
}

/// `check` on a copy of `disk` after a power loss, for every answer to it.
pub fn after_every_loss(disk: &Disk, mut check: impl FnMut(&mut Disk)) {
    let runs = every(|chooser| {
        let mut after = disk.clone();
        after.power_loss(chooser);
        check(&mut after);
    });
    assert!(!runs.is_empty());
}

/// `check` on a copy of `disk` after a power loss, for 16 seeds.
pub fn after_seeded_losses(disk: &Disk, mut check: impl FnMut(&mut Disk)) {
    for seed in 0..16 {
        let mut after = disk.clone();
        after.power_loss(&mut Chooser::seeded(seed));
        check(&mut after);
    }
}
