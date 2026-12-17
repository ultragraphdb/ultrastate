// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Store` on a disk that fails it, for each row of the design's table of faults.

use crate::utils_tests::{identity, settle_store, Crash, SimNodeIo};
use longshore_common::sim::PlacedFault;
use synod_node::{Place, Store, StoreStatus, StoredNode};

const OLD: StoredNode = StoredNode::from_fields([-1; 5]);
const NEW: StoredNode = StoredNode::from_fields([1; 5]);

const FAULTS: [PlacedFault; 9] = [
    PlacedFault::Fail,
    PlacedFault::FailAfter,
    PlacedFault::ShortWrite,
    PlacedFault::TornReported,
    PlacedFault::TornSilent,
    PlacedFault::LostReported,
    PlacedFault::LostSilent,
    PlacedFault::MisdirectedWrite,
    PlacedFault::MisdirectedRead,
];

const CRASHES: [Crash; 2] = [Crash::Process, Crash::Power];

/// The operations in a put, and in a start.
const PUT: u64 = 7;
const START: u64 = 11;

/// The seeds that decide what a power loss keeps.
const SEEDS: u64 = 16;

fn made(seed: u64) -> (Store, SimNodeIo) {
    let mut io = SimNodeIo::new(seed, 512, seed % 2 == 1);
    let mut store = Store::create(identity(0), OLD, &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Held);
    (store, io)
}

/// What a start finds, or the one after it if the fault has hit the first; `None` if no copy is left.
fn left(io: &mut SimNodeIo) -> Option<StoredNode> {
    for _ in 0..2 {
        let mut store = Store::open(identity(0), io);
        if settle_store(&mut store, io) == StoreStatus::Held {
            return Some(*store.held());
        }
        io.crash(Crash::Process);
    }
    None
}

fn found(io: &mut SimNodeIo) -> StoredNode {
    left(io).unwrap()
}

#[test]
fn after_any_fault_in_a_put_nothing_held_is_lost() {
    let mut failed = 0;
    for seed in 0..8 {
        for fault in FAULTS {
            for nth in 1..=PUT {
                for crash in CRASHES {
                    let (mut store, mut io) = made(seed);
                    io.place_fault(nth, fault);
                    store.put(NEW, &mut io);
                    let end = settle_store(&mut store, &mut io);
                    io.crash(crash);
                    let after = found(&mut io);
                    match end {
                        StoreStatus::Held => assert_eq!(after, NEW, "{fault:?} at {nth}"),
                        StoreStatus::Failed => {
                            failed += 1;
                            assert!(after == OLD || after == NEW, "{fault:?} at {nth}");
                        }
                        StoreStatus::Working | StoreStatus::Refused => panic!("{end:?}"),
                    }
                }
            }
        }
    }
    assert!(failed > 0);
}

#[test]
fn a_write_the_disk_loses_silently_is_noticed() {
    let lost = [
        PlacedFault::LostSilent,
        PlacedFault::TornSilent,
        PlacedFault::MisdirectedWrite,
    ];
    for fault in lost {
        for write in [1, 4] {
            let (mut store, mut io) = made(0);
            io.place_fault(write, fault);
            store.put(NEW, &mut io);
            let end = settle_store(&mut store, &mut io);
            assert_eq!(end, StoreStatus::Failed, "{fault:?} at {write}");
        }
    }
}

#[test]
fn after_any_fault_in_a_start_the_record_is_still_there() {
    for seed in 0..8 {
        for fault in FAULTS {
            for nth in 1..=START {
                for crash in CRASHES {
                    let (_, mut io) = made(seed);
                    io.crash(crash);
                    io.place_fault(nth, fault);
                    assert_eq!(found(&mut io), OLD, "{fault:?} at {nth}");
                    io.crash(Crash::Power);
                    assert_eq!(found(&mut io), OLD, "{fault:?} at {nth}");
                }
            }
        }
    }
}

/// After a failed sync the system still shows the first copy, but the disk will never hold it. The
/// start that reads it has to store it anew before anyone may rely on it.
#[test]
fn a_copy_that_will_never_reach_the_disk_is_stored_again() {
    let (mut store, mut io) = made(0);
    io.place_fault(2, PlacedFault::Fail);
    store.put(NEW, &mut io);
    assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Failed);
    io.crash(Crash::Process);
    assert_eq!(found(&mut io), NEW, "the system shows it");
    io.crash(Crash::Power);
    assert_eq!(found(&mut io), NEW, "and now the disk has it");

    let (mut other, mut disk) = made(0);
    disk.place_fault(2, PlacedFault::Fail);
    other.put(NEW, &mut disk);
    assert_eq!(settle_store(&mut other, &mut disk), StoreStatus::Failed);
    disk.crash(Crash::Power);
    assert_eq!(found(&mut disk), OLD, "without that start it is gone");
}

#[test]
fn one_damaged_copy_is_repaired_and_two_are_refused() {
    for place in [Place::First, Place::Second] {
        for byte in [0, 8, 600, 4095] {
            let (_, mut io) = made(0);
            io.damage(place, byte);
            io.crash(Crash::Process);
            assert_eq!(found(&mut io), OLD);
            io.damage(place.other(), byte);
            io.crash(Crash::Process);
            assert_eq!(found(&mut io), OLD, "the first was repaired");

            io.damage(Place::First, byte);
            io.damage(Place::Second, byte);
            io.crash(Crash::Process);
            let mut store = Store::open(identity(0), &mut io);
            assert_eq!(settle_store(&mut store, &mut io), StoreStatus::Refused);
        }
    }
}

/// A fault and a power loss at any moment. Both copies are gone only if the power loss tears the
/// first, and the write that should repair it hits the second instead.
#[test]
fn a_fault_and_a_crash_at_any_moment_of_a_put_leave_one_copy() {
    let mut gone = 0;
    for (seed, fault, nth, polls) in fault_and_moment(PUT) {
        let (mut store, mut io) = made(seed);
        io.place_fault(nth, fault);
        store.put(NEW, &mut io);
        for _ in 0..polls {
            let _status: StoreStatus = store.poll(&mut io);
        }
        io.crash(Crash::Power);
        match left(&mut io) {
            Some(after) => assert!(after == OLD || after == NEW, "{fault:?} at {nth}, {polls}"),
            None => {
                // Two operations of the put, and the start's fifth: its first write.
                assert!(matches!(fault, PlacedFault::MisdirectedWrite));
                assert_eq!((nth, polls), (7, 1));
                gone += 1;
            }
        }
    }
    assert!(gone > 0);
}

/// A misdirected write of a start can destroy the other copy, which holds the same. The start has to
/// notice, for the next put may lose the first copy to a power loss.
#[test]
fn a_fault_in_a_start_and_a_crash_in_the_next_put_leave_one_copy() {
    let mut put = 0;
    for (seed, fault, nth, polls) in fault_and_moment(START) {
        let (_, mut io) = made(seed);
        io.crash(Crash::Process);
        io.place_fault(nth, fault);
        let mut store = Store::open(identity(0), &mut io);
        if settle_store(&mut store, &mut io) != StoreStatus::Held {
            continue;
        }
        store.put(NEW, &mut io);
        for _ in 0..polls {
            let _status: StoreStatus = store.poll(&mut io);
        }
        io.crash(Crash::Power);
        let after = found(&mut io);
        assert!(after == OLD || after == NEW, "{fault:?} at {nth}, {polls}");
        put += 1;
    }
    assert!(put > 0);
}

/// The process ends during a put, the second copy is damaged, and the power fails during the next
/// start. Only where it tears the first copy, not synced yet, are both gone. Then the start refuses.
#[test]
fn damage_and_a_power_loss_lose_the_node_only_before_the_first_sync() {
    let mut refused = 0;
    for seed in 0..SEEDS {
        for polls in 0..=PUT {
            for start_polls in 0..=START {
                let (mut store, mut io) = made(seed);
                store.put(NEW, &mut io);
                for _ in 0..polls {
                    let _status: StoreStatus = store.poll(&mut io);
                }
                io.crash(Crash::Process);
                io.damage(Place::Second, 600);
                store = Store::open(identity(0), &mut io);
                for _ in 0..start_polls {
                    let _status: StoreStatus = store.poll(&mut io);
                }
                io.crash(Crash::Power);
                store = Store::open(identity(0), &mut io);
                if settle_store(&mut store, &mut io) == StoreStatus::Refused {
                    // Neither the put nor the start has come to the end of its sync.
                    assert!(polls == 1 && start_polls < 2, "{polls}, {start_polls}");
                    refused += 1;
                }
            }
        }
    }
    assert!(refused > 0);
}

/// Every fault at each of `ops` operations, and every moment in a put.
fn fault_and_moment(ops: u64) -> impl Iterator<Item = (u64, PlacedFault, u64, u64)> {
    (0..SEEDS).flat_map(move |seed| {
        FAULTS.into_iter().flat_map(move |fault| {
            (1..=ops).flat_map(move |nth| (0..=PUT).map(move |polls| (seed, fault, nth, polls)))
        })
    })
}
