// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Store` on a disk that works, and of crashes at every moment.

use crate::utils_tests::{identity, settle_store, Crash, Happened, SimNodeIo};
use synod_node::{DiskOp, Finished, Store, StoreStatus, StoredNode};

const OLD: StoredNode = StoredNode::from_fields([-1; 5]);
const NEW: StoredNode = StoredNode::from_fields([1; 5]);

/// The calls to the system in a put, and in a start.
const PUT: u64 = 6;
const START: u64 = 10;

/// Every way to be cut off, and the seeds that decide what a power loss keeps.
fn cases() -> impl Iterator<Item = (u64, Crash)> {
    (0..48).flat_map(|seed| [Crash::Process, Crash::Power].map(|crash| (seed, crash)))
}

/// A store that holds `OLD`, and its disk.
fn made(seed: u64) -> (Store, SimNodeIo) {
    let mut io = SimNodeIo::new(seed);
    let mut store = Store::create(identity(0), OLD, &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
    (store, io)
}

fn poll(store: &mut Store, io: &mut SimNodeIo, times: u64) {
    for _ in 0..times {
        let _status: StoreStatus = store.poll(io);
    }
}

/// What a new start finds.
fn found(io: &mut SimNodeIo) -> StoredNode {
    let mut store = Store::open(identity(0), io);
    assert_eq!(settle_store(&mut store, io), StoreStatus::Held);
    *store.held()
}

fn started(io: &mut SimNodeIo) -> Vec<DiskOp> {
    let op = |h| match h {
        Happened::Started(op) => Some(op),
        Happened::Finished(..) | Happened::Sent(..) | Happened::Told(_) => None,
    };
    io.happened().into_iter().filter_map(op).collect()
}

#[test]
fn a_record_takes_its_name_only_once_it_is_on_the_disk() {
    use DiskOp::{Read, Rename, Sync, SyncDirectory, Write};
    let (mut store, mut io) = made(0);
    let with_read = [Read, Write, Sync, Rename, SyncDirectory];
    assert_eq!(started(&mut io), with_read, "to create");
    store.put(NEW, &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
    assert_eq!(started(&mut io), with_read[1..], "to put");
    io.crash(Crash::Process);
    assert_eq!(found(&mut io), NEW);
    assert_eq!(started(&mut io), with_read, "to start");
}

#[test]
fn what_is_held_survives_every_crash() {
    for (seed, crash) in cases() {
        let (mut store, mut io) = made(seed);
        store.put(NEW, &mut io);
        assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
        io.crash(crash);
        assert_eq!(found(&mut io), NEW);
        io.crash(Crash::Power);
        assert_eq!(found(&mut io), NEW);
    }
}

#[test]
fn two_crashes_in_a_row_leave_the_old_record_or_the_new_one() {
    let mut met = [0; 2];
    for (seed, crash) in cases() {
        for polls in 0..=PUT {
            for start_polls in 0..=START {
                let (mut store, mut io) = made(seed);
                store.put(NEW, &mut io);
                poll(&mut store, &mut io, polls);
                io.crash(crash);
                store = Store::open(identity(0), &mut io);
                poll(&mut store, &mut io, start_polls);
                io.crash(Crash::Power);
                let after = found(&mut io);
                assert!(after == OLD || after == NEW, "{after:?}");
                met[usize::from(after == NEW)] += 1;
                io.crash(Crash::Power);
                assert_eq!(found(&mut io), after, "what a start has stored stays");
            }
        }
    }
    assert!(met.iter().all(|n| *n > 0), "both occur: {met:?}");
}

#[test]
fn a_record_half_made_is_made_again() {
    for (seed, crash) in cases() {
        for polls in 0..=START {
            let mut io = SimNodeIo::new(seed);
            let mut store = Store::create(identity(0), OLD, &mut io);
            poll(&mut store, &mut io, polls);
            io.crash(crash);
            store = Store::create(identity(0), OLD, &mut io);
            assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
            io.crash(Crash::Power);
            assert_eq!(found(&mut io), OLD);
        }
    }
}

#[test]
fn to_create_leaves_a_record_that_is_there() {
    let (mut store, mut io) = made(0);
    store.put(NEW, &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
    io.crash(Crash::Process);
    store = Store::create(identity(0), OLD, &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
    assert_eq!(store.held(), &NEW);
}

#[test]
fn without_a_record_a_start_is_refused() {
    let mut io = SimNodeIo::new(0);
    let mut store = Store::open(identity(0), &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Refused);
    let end = Happened::Finished(DiskOp::Read, Finished::Missing);
    assert_eq!(io.happened(), [Happened::Started(DiskOp::Read), end]);
    assert_eq!(
        store.poll(&mut io),
        StoreStatus::Refused,
        "it stays refused"
    );
    assert_eq!(io.happened(), []);
}

#[test]
fn the_record_of_another_node_is_refused_even_to_create() {
    let (_, mut io) = made(0);
    io.crash(Crash::Process);
    let mut store = Store::open(identity(1), &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Refused);
    io.crash(Crash::Process);
    store = Store::create(identity(1), OLD, &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Refused);
}
