// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Store` on a disk that works, and of crashes at every moment.

use crate::utils_tests::{identity, settle_store, Crash, Happened, SimNodeIo};
use synod_node::{DiskOp, Finished, Place, Store, StoreStatus, StoredNode};

const OLD: StoredNode = StoredNode::from_fields([-1; 5]);
const NEW: StoredNode = StoredNode::from_fields([1; 5]);

/// The seeds that decide what a power loss keeps.
const SEEDS: u64 = 48;

/// Every way to set up a disk, and every way to be cut off.
fn cases() -> impl Iterator<Item = (u64, u32, bool, Crash)> {
    let disks = [(4096, false), (512, false), (512, true)];
    (0..SEEDS).flat_map(move |seed| {
        disks.into_iter().flat_map(move |(sector, any)| {
            [Crash::Process, Crash::Power].map(|crash| (seed, sector, any, crash))
        })
    })
}

/// A store that holds `OLD`, and its disk.
fn made(seed: u64, sector: u32, any_sectors: bool) -> (Store, SimNodeIo) {
    let mut io = SimNodeIo::new(seed, sector, any_sectors);
    let mut store = Store::create(identity(0), OLD, &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
    (store, io)
}

/// What a new start finds.
fn found(io: &mut SimNodeIo) -> StoredNode {
    let mut store = Store::open(identity(0), io);
    assert_eq!(settle_store(&mut store, io), StoreStatus::Held);
    *store.held()
}

fn started(happened: &[Happened]) -> Vec<DiskOp> {
    happened
        .iter()
        .filter_map(|h| match h {
            Happened::Started(op) => Some(*op),
            Happened::Finished(..) | Happened::Sent(..) | Happened::Told(_) => None,
        })
        .collect()
}

#[test]
fn each_job_is_the_row_of_operations_the_design_names() {
    use DiskOp::{Create, Open, Read, Sync, SyncDirectory, Write};
    use Place::{First, Second};
    let rewrite = |place: Place| {
        let other = place.other();
        let first = [Write(place), Sync, Read(place)];
        let second = [Write(other), Sync, Read(other), Read(place)];
        [&first[..], &second].concat()
    };
    let find = [Open, Sync, Read(First), Read(Second)];
    let (mut store, mut io) = made(0, 512, false);
    let create = [Create, Write(First), Write(Second), Sync, SyncDirectory];
    let reads = [Read(First), Read(Second)];
    assert_eq!(started(&io.happened()), [&create[..], &reads].concat());

    store.put(NEW, &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
    assert_eq!(started(&io.happened()), rewrite(First));

    // Both copies are the same, or the second is damaged: the first is surely on the disk.
    for damaged in [false, true] {
        if damaged {
            io.damage(Second, 700);
        }
        io.crash(Crash::Process);
        assert_eq!(found(&mut io), NEW);
        assert_eq!(
            started(&io.happened()),
            [&find[..], &rewrite(Second)].concat()
        );
    }

    io.damage(First, 700);
    io.crash(Crash::Process);
    assert_eq!(found(&mut io), NEW);
    assert_eq!(
        started(&io.happened()),
        [&find[..], &rewrite(First)].concat()
    );

    // Cut off after the first write: the copies differ, and the second is surely on the disk.
    store.put(OLD, &mut io);
    assert_eq!(store.poll(&mut io), StoreStatus::Working);
    io.crash(Crash::Process);
    let _put: Vec<Happened> = io.happened();
    assert_eq!(found(&mut io), OLD);
    assert_eq!(
        started(&io.happened()),
        [&find[..], &rewrite(First)].concat()
    );
}

#[test]
fn what_is_held_survives_every_crash() {
    for (seed, sector, any, crash) in cases() {
        let (_, mut io) = made(seed, sector, any);
        io.crash(crash);
        assert_eq!(found(&mut io), OLD);
        io.crash(Crash::Process);
        let mut store = Store::open(identity(0), &mut io);
        assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
        store.put(NEW, &mut io);
        assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
        io.crash(crash);
        assert_eq!(found(&mut io), NEW);
    }
}

#[test]
fn a_crash_during_a_put_leaves_the_old_record_or_the_new_one() {
    let mut met = [0; 2];
    for (seed, sector, any, crash) in cases() {
        // Cut off after each of the seven operations, and before the first.
        for polls in 0..=7 {
            let (mut store, mut io) = made(seed, sector, any);
            store.put(NEW, &mut io);
            for _ in 0..polls {
                let _status: StoreStatus = store.poll(&mut io);
            }
            io.crash(crash);
            // The first start is cut off as well, by a power loss.
            let mut first = Store::open(identity(0), &mut io);
            for _ in 0..seed % 12 {
                let _status: StoreStatus = first.poll(&mut io);
            }
            io.crash(Crash::Power);
            let after = found(&mut io);
            assert!(after == OLD || after == NEW, "{after:?}");
            met[usize::from(after == NEW)] += 1;
            // What a start has stored again stays.
            io.crash(Crash::Power);
            assert_eq!(found(&mut io), after);
        }
    }
    assert!(met.iter().all(|n| *n > 0), "both outcomes occur: {met:?}");
}

#[test]
fn a_file_half_made_is_made_again() {
    for (seed, sector, any, crash) in cases() {
        for polls in 0..9 {
            let mut io = SimNodeIo::new(seed, sector, any);
            let mut store = Store::create(identity(0), OLD, &mut io);
            for _ in 0..polls {
                let _status: StoreStatus = store.poll(&mut io);
            }
            io.crash(crash);
            store = Store::create(identity(0), OLD, &mut io);
            assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
            io.crash(Crash::Power);
            assert_eq!(found(&mut io), OLD);
        }
    }
}

#[test]
fn without_a_file_a_start_is_refused() {
    let mut io = SimNodeIo::new(0, 512, false);
    let mut store = Store::open(identity(0), &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Refused);
    let end = Happened::Finished(DiskOp::Open, Finished::Missing);
    assert_eq!(io.happened(), [Happened::Started(DiskOp::Open), end]);
    assert_eq!(
        store.poll(&mut io),
        StoreStatus::Refused,
        "it stays refused"
    );
    assert_eq!(io.happened(), []);
}

#[test]
fn the_record_of_another_node_is_refused() {
    let (_, mut io) = made(0, 512, false);
    io.crash(Crash::Process);
    let mut store = Store::open(identity(1), &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Refused);
}
