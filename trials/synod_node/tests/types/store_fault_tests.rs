// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Store` on a disk that reports a failure, for each row of the design's table of faults.

use crate::utils_tests::{identity, settle_store, Crash, SimNodeIo};
use longshore_common::sim::PlacedFault;
use synod_node::{Store, StoreStatus, StoredNode};

const OLD: StoredNode = StoredNode::from_fields([-1; 5]);
const NEW: StoredNode = StoredNode::from_fields([1; 5]);

/// What a disk can report: it failed and did nothing, or did it nevertheless.
const FAULTS: [PlacedFault; 2] = [PlacedFault::Fail, PlacedFault::FailAfter];

/// The calls to the system in a put, and in a start.
const PUT: u64 = 6;
const START: u64 = 10;

/// The seeds that decide what a power loss keeps.
const SEEDS: u64 = 32;

fn made(seed: u64) -> (Store, SimNodeIo) {
    let mut io = SimNodeIo::new(seed);
    let mut store = Store::create(identity(0), OLD, &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
    (store, io)
}

/// What a start finds, or the one after it if the fault has hit the first.
fn found(io: &mut SimNodeIo) -> StoredNode {
    for _ in 0..2 {
        let mut store = Store::open(identity(0), io);
        let end = settle_store(&mut store, io);
        if end == StoreStatus::Held {
            return *store.held();
        }
        assert_eq!(end, StoreStatus::Failed, "no fault has a start refused");
        io.crash(Crash::Process);
    }
    panic!("one fault stops at most one start")
}

#[test]
fn a_failure_at_any_moment_stops_the_store() {
    for fault in FAULTS {
        for nth in 1..=PUT {
            let (mut store, mut io) = made(0);
            io.place_fault(nth, fault);
            store.put(NEW, &mut io);
            let end = settle_store(&mut store, &mut io);
            assert_eq!(end, StoreStatus::Failed, "{fault:?} at {nth}");
            assert_eq!(store.poll(&mut io), StoreStatus::Failed, "it stays so");
        }
    }
}

/// A failure, a crash at any moment, and a power loss at any moment of the next start.
#[test]
fn after_a_failure_there_is_the_old_record_or_the_new_one() {
    for seed in 0..SEEDS {
        for fault in FAULTS {
            for nth in 1..=PUT + START {
                for start_polls in 0..=START {
                    let (mut store, mut io) = made(seed);
                    io.place_fault(nth, fault);
                    store.put(NEW, &mut io);
                    let end = settle_store(&mut store, &mut io);
                    io.crash(Crash::Process);
                    let mut next = Store::open(identity(0), &mut io);
                    for _ in 0..start_polls {
                        let _status: StoreStatus = next.poll(&mut io);
                    }
                    io.crash(Crash::Power);
                    let after = found(&mut io);
                    let held = end == StoreStatus::Held;
                    assert!(after == NEW || after == OLD && !held, "{fault:?} at {nth}");
                    io.crash(Crash::Power);
                    assert_eq!(found(&mut io), after, "what a start has stored stays");
                }
            }
        }
    }
}

/// After the sync of the directory failed, the system still shows the new record under its name, but
/// the disk will never have it there. A start has to store it anew before anyone may rely on it.
#[test]
fn a_record_that_will_never_reach_the_disk_is_stored_again() {
    let failed = || {
        let (mut store, mut io) = made(0);
        io.place_fault(PUT, PlacedFault::Fail);
        store.put(NEW, &mut io);
        assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Failed);
        io
    };
    let mut io = failed();
    io.crash(Crash::Process);
    assert_eq!(found(&mut io), NEW, "the system shows it");
    io.crash(Crash::Power);
    assert_eq!(found(&mut io), NEW, "and now the disk has it");

    let mut other = failed();
    other.crash(Crash::Power);
    assert_eq!(found(&mut other), OLD, "without that start it is gone");
}
