// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Unsynced changes to directories: their order, a full list, a failed
//! sync, and many runs that must leave a consistent tree.

use crate::utils_tests::disk::{config, disk, every, put, put_durable, sync_path, DIR};
use ultrastate_sim::{Chooser, Disk, DiskError, DiskFaults, Kind};

fn exists(d: &mut Disk, path: &[u8]) -> bool {
    d.status(path, 0).is_ok()
}

#[test]
fn a_child_waits_for_its_directory() {
    let mut d = disk();
    d.make_dir(b"/d", 0).unwrap();
    put(&mut d, 0, b"/d/f", b"x");
    d.sync(0, 0, &mut Chooser::seeded(0)).unwrap();
    sync_path(&mut d, b"/d");
    assert!(!d.is_durable());
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        (exists(&mut d, b"/d"), exists(&mut d, b"/d/f"))
    });
    assert!(after.contains(&(false, false)));
    assert!(after.contains(&(true, true)));
    assert!(!after.contains(&(false, true)));
    sync_path(&mut d, b"/");
    d.close(0, 0).unwrap();
    assert!(d.is_durable());
}

#[test]
fn a_full_list_of_directory_changes() {
    let mut d = Disk::new(config().with_dir_log_entries(2));
    for path in [b"/a", b"/b", b"/c"] {
        d.make_dir(path, 0).unwrap();
    }
    assert_eq!(d.forced_dir_changes(), 1);
    assert_eq!(d.forced_writes(), 0);
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        exists(&mut d, b"/a")
    });
    assert_eq!(after, [true; 4]);
}

#[test]
fn a_full_list_drops_a_change_none_can_make_durable() {
    let mut d = Disk::new(config().with_dir_log_entries(1));
    d.make_dir(b"/a", 0).unwrap();
    d.set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
    d.open(0, b"/", DIR, 0).unwrap();
    assert_eq!(d.sync(0, 0, &mut Chooser::seeded(0)), Err(DiskError::Io));
    d.set_faults(DiskFaults::NONE);
    d.make_dir(b"/b", 0).unwrap();
    assert_eq!(d.forced_dir_changes(), 1);
    assert!(exists(&mut d, b"/a"));
    d.power_loss(&mut Chooser::seeded(0));
    assert!(!exists(&mut d, b"/a"));
}

#[test]
fn a_failed_sync_of_a_directory() {
    let mut d = disk();
    d.make_dir(b"/a", 0).unwrap();
    d.set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
    d.open(0, b"/", DIR, 0).unwrap();
    assert_eq!(d.sync(0, 0, &mut Chooser::seeded(0)), Err(DiskError::Io));
    d.set_faults(DiskFaults::NONE);
    d.make_dir(b"/b", 0).unwrap();
    d.sync(0, 0, &mut Chooser::seeded(0)).unwrap();
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        (exists(&mut d, b"/a"), exists(&mut d, b"/b"))
    });
    assert_eq!(after, [(false, true)]);
}

#[test]
fn a_rename_across_directories_needs_both() {
    let mut d = disk();
    d.make_dir(b"/s", 0).unwrap();
    d.make_dir(b"/t", 0).unwrap();
    put_durable(&mut d, b"/s/f", b"x");
    sync_path(&mut d, b"/");
    d.rename(b"/s/f", b"/t/f", 0).unwrap();
    sync_path(&mut d, b"/s");
    assert!(!d.is_durable());
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        (exists(&mut d, b"/s/f"), exists(&mut d, b"/t/f"))
    });
    assert!(after.contains(&(true, false)));
    assert!(after.contains(&(false, true)));
    sync_path(&mut d, b"/t");
    assert!(d.is_durable());
}

#[test]
fn a_poisoned_rename_across_directories() {
    for poisoned in [&b"/s"[..], b"/t"] {
        let mut d = disk();
        d.make_dir(b"/s", 0).unwrap();
        d.make_dir(b"/t", 0).unwrap();
        put_durable(&mut d, b"/s/f", b"x");
        sync_path(&mut d, b"/");
        d.rename(b"/s/f", b"/t/f", 0).unwrap();
        d.set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
        d.open(0, poisoned, DIR, 0).unwrap();
        assert_eq!(d.sync(0, 0, &mut Chooser::seeded(0)), Err(DiskError::Io));
        d.set_faults(DiskFaults::NONE);
        sync_path(&mut d, b"/s");
        sync_path(&mut d, b"/t");
        d.power_loss(&mut Chooser::seeded(0));
        assert!(exists(&mut d, b"/s/f"));
        assert!(!exists(&mut d, b"/t/f"));
    }
}

#[test]
fn a_removed_directory_entry_and_a_new_one_of_the_same_name() {
    let mut d = disk();
    put_durable(&mut d, b"/f", b"old");
    d.remove(b"/f", 0).unwrap();
    put(&mut d, 0, b"/f", b"new");
    d.close(0, 0).unwrap();
    sync_path(&mut d, b"/f");
    let after = every(|c| {
        let mut d = d.clone();
        d.power_loss(c);
        crate::utils_tests::disk::read_all(&mut d, b"/f").ok()
    });
    assert!(after.contains(&Some(b"old".to_vec())));
    assert!(after.contains(&Some(b"new".to_vec())));
    assert!(after.contains(&None));
    sync_path(&mut d, b"/");
    assert!(d.is_durable());
}

/// Whether every path in `d` lies in a directory that is there.
fn a_tree(d: &Disk) -> bool {
    let c = d.contents();
    (0..c.len()).all(|i| {
        let p = c.path(i);
        let cut = p.iter().rposition(|&b| b == b'/').unwrap_or(0);
        cut == 0 || c.file(&p[..cut]).is_none() && (0..c.len()).any(|j| c.path(j) == &p[..cut])
    })
}

/// The paths the runs below use: nested, so that directories move under
/// each other, and one long enough that a move can make it too long.
const NAMES: [&[u8]; 10] = [
    b"/a",
    b"/b",
    b"/a/x",
    b"/b/x",
    b"/a/x/z",
    b"/b/x/z",
    b"/a/b",
    b"/b/a",
    b"/c",
    b"/a/x/zzzz",
];

/// One random call on names, or a sync, or (rarely) a power loss; whether
/// it succeeded.
fn step(d: &mut Disk, c: &mut Chooser) -> bool {
    let pick = |from: &mut Chooser| NAMES[from.below(Kind::Pick, NAMES.len() as u64) as usize];
    let fails = if c.below(Kind::Pick, 6) == 0 {
        1_000_000
    } else {
        0
    };
    d.set_faults(DiskFaults::NONE.with_sync_fail(fails));
    let done = match c.below(Kind::Pick, 15) {
        0..=2 => d.make_dir(pick(c), 0),
        3 | 4 => d
            .open(0, pick(c), crate::utils_tests::disk::NEW, 0)
            .and_then(|()| d.close(0, 0)),
        5..=7 => d.rename(pick(c), pick(c), 0),
        8 => d.remove(pick(c), 0),
        9..=13 => {
            let path = pick(c);
            let flags = match d.status(path, 0) {
                Ok(s) if s.is_dir() => DIR,
                _ => crate::utils_tests::disk::RW,
            };
            let root = c.below(Kind::Pick, 3) == 0;
            let path = if root { &b"/"[..] } else { path };
            let flags = if root { DIR } else { flags };
            d.open(1, path, flags, 0).and_then(|()| {
                let r = d.sync(1, 0, c);
                d.close(1, 0).and(r)
            })
        }
        _ => {
            d.power_loss(c);
            assert!(d.is_durable());
            Ok(())
        }
    };
    done.is_ok()
}

#[test]
fn many_runs_leave_a_consistent_tree() {
    for seed in 0..400 {
        let entries = [1, 2, 3, 64][seed as usize % 4];
        let config = config().with_max_name_len(10).with_dir_log_entries(entries);
        let mut d = Disk::new(config);
        let mut c = Chooser::seeded(seed);
        let mut done = 0;
        for at in 0..120 {
            done += usize::from(step(&mut d, &mut c));
            assert!(a_tree(&d), "seed {seed} step {at}");
        }
        assert!(done > 20, "seed {seed}: {done}");
        d.power_loss(&mut c);
        assert!(d.is_durable(), "seed {seed}");
        assert!(a_tree(&d), "seed {seed}");
        let again = Disk::from_contents(config, &d.contents()).unwrap();
        assert_eq!(again.contents(), d.contents());
    }
}

#[test]
fn a_durable_name_that_a_move_makes_too_long_is_lost() {
    let mut d = Disk::new(config().with_max_name_len(8));
    d.make_dir(b"/d", 0).unwrap();
    sync_path(&mut d, b"/");
    put_durable(&mut d, b"/d/abcd", b"x");
    d.rename(b"/d/abcd", b"/d/a", 0).unwrap();
    d.set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
    d.open(0, b"/d", DIR, 0).unwrap();
    assert_eq!(d.sync(0, 0, &mut Chooser::seeded(0)), Err(DiskError::Io));
    d.close(0, 0).unwrap();
    d.set_faults(DiskFaults::NONE);
    d.rename(b"/d", b"/longd", 0).unwrap();
    assert!(exists(&mut d, b"/longd/a"));
    sync_path(&mut d, b"/");
    d.power_loss(&mut Chooser::seeded(0));
    assert!(exists(&mut d, b"/longd"));
    assert!(!exists(&mut d, b"/longd/a"));
    assert!(d.contents().file(b"/longd/abcd").is_none());
    assert_eq!(d.contents().len(), 1);
}
