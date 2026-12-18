// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A binary whose allocator aborts on any allocation, free or growth while
//! a run is sealed: the disk allocates when it is built and in no call.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::io::Write;
use ultrastate_sim::{
    Chooser, Contents, Digest, Digester, Disk, DiskConfig, DiskFaults, OpenFlags, PlacedFault,
};

thread_local! {
    /// Whether this thread's run is sealed.
    static SEALED: Cell<bool> = const { Cell::new(false) };
}

/// The system's allocator, which aborts while this thread is sealed.
struct Guard;

/// Abort, unless this thread is sealed and not unwinding a panic, whose
/// report allocates.
fn check() {
    if SEALED.try_with(Cell::get).unwrap_or(false) && !std::thread::panicking() {
        let _unreported: std::io::Result<()> =
            std::io::stderr().write_all(b"sealed: the heap was used in a sealed run\n");
        std::process::abort();
    }
}

// SAFETY: every call is the system allocator's, with the caller's
// promises; the check allocates nothing.
unsafe impl GlobalAlloc for Guard {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        check();
        // SAFETY: as the caller promises.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        check();
        // SAFETY: as the caller promises.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        check();
        // SAFETY: as the caller promises.
        unsafe { System.dealloc(at, layout) }
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        check();
        // SAFETY: as the caller promises.
        unsafe { System.realloc(at, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: Guard = Guard;

/// Lifts the seal when dropped, also by a panic.
struct Seal;

impl Drop for Seal {
    fn drop(&mut self) {
        SEALED.with(|s| s.set(false));
    }
}

/// `run` with the heap sealed.
fn sealed<R>(run: impl FnOnce() -> R) -> R {
    SEALED.with(|s| s.set(true));
    let _seal = Seal;
    run()
}

const RW: OpenFlags = OpenFlags::NONE.with_read(true).with_write(true);

/// Each fault at a quarter, many-sector writes in every sector.
const FAULTS: DiskFaults = DiskFaults::NONE
    .with_short_write(250_000)
    .with_torn_reported(250_000)
    .with_torn_silent(250_000)
    .with_lost_reported(250_000)
    .with_lost_silent(250_000)
    .with_misdirected_write(250_000)
    .with_read_error(250_000)
    .with_bit_flip(250_000)
    .with_sync_fail(250_000)
    .with_reserve_refused(250_000)
    .with_punch_refused(250_000)
    .with_any_sectors(true);

const PLACED: [PlacedFault; 9] = [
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

/// 1 for an error, 0 for a success.
fn failed<T, E>(result: &Result<T, E>) -> u64 {
    u64::from(result.is_err())
}

/// Every call of the disk, under faults by rate and by place, with power
/// losses, digests and contents: the faults it met, the errors it saw, how
/// often all was durable, and the digests folded.
fn every_call(
    d: &mut Disk,
    out: &mut Contents,
    c: &mut Chooser,
    buf: &mut [u8],
) -> (u64, u64, u64, u128) {
    let (mut errors, mut digests, mut durable) = (0, 0, 0);
    let op = Cell::new(0);
    let next = || {
        op.set(op.get() + 1);
        op.get()
    };
    for round in 0..200u64 {
        let fault = PLACED[(round % 9) as usize];
        d.place(op.get() + 1 + round % 13, fault);
        let at = (round * 977) % 6000;
        errors += failed(&d.make_dir(b"/d", next()));
        errors += failed(&d.open(0, b"/d/f", RW.with_create(true), next()));
        errors += failed(&d.open(
            1,
            b"/g",
            RW.with_create(true).with_durable(round % 4 == 0),
            next(),
        ));
        errors += failed(&d.write(0, at, &buf[..1500], next(), c));
        let pieces: [&[u8]; 2] = [&buf[..700], &buf[..100]];
        errors += failed(&d.write_gather(1, at / 2, &pieces, next(), c));
        errors += failed(&d.read(0, at / 3, buf, next(), c));
        errors += failed(&d.read(1, 0, buf, next(), c));
        errors += failed(&d.sync(0, next(), c));
        errors += failed(&d.reserve(1, at, 900, round % 2 == 0, next(), c));
        errors += failed(&d.punch(0, at, 600, next(), c));
        errors += failed(&d.status(b"/d/f", next()));
        errors += failed(&d.rename(b"/g", b"/d/h", next()));
        errors += failed(&d.rename(b"/d/h", b"/g", next()));
        errors += failed(&d.open(
            2,
            b"/d",
            OpenFlags::NONE.with_read(true).with_directory(true),
            next(),
        ));
        errors += failed(&d.sync(2, next(), c));
        errors += failed(&d.flip_bit(b"/g", at % 50, (round % 8) as u8));
        errors += failed(&d.close(2, next()));
        if round % 7 == 3 {
            errors += failed(&d.remove(b"/d/f", next()));
        }
        let mut digester = Digester::new();
        d.digest(&mut digester);
        digests ^= digester.digest();
        assert!(d.contents_into(out).is_ok());
        durable += u64::from(d.is_durable());
        match round % 10 {
            4 => d.process_exit(),
            9 => d.power_loss(c),
            _ => {}
        }
        errors += failed(&d.close(0, next()));
        errors += failed(&d.close(1, next()));
    }
    let n = d.counters();
    let met = n.short_write()
        + n.torn_reported()
        + n.torn_silent()
        + n.lost_reported()
        + n.lost_silent()
        + n.misdirected_write()
        + n.misdirected_read()
        + n.read_error()
        + n.bit_flip()
        + n.sync_fail()
        + n.reserve_refused()
        + n.punch_refused()
        + n.placed_fail()
        + n.placed_fail_after();
    (met, errors, durable, digests)
}

#[test]
fn a_sealed_run() {
    let config = DiskConfig::BASE
        .with_max_files(4)
        .with_max_dirs(2)
        .with_max_bytes_per_file(8192)
        .with_max_name_len(32)
        .with_write_log_entries(4)
        .with_write_log_bytes(4096)
        .with_dir_log_entries(2)
        .with_read_error_sectors(4)
        .with_handles(4)
        .with_placed_faults(16)
        .with_check_digests(true);
    let mut d = Disk::new(config);
    d.set_faults(FAULTS);
    let mut out = Contents::new(config);
    let mut c = Chooser::seeded(7);
    let mut buf = vec![0x5a; 2000];
    let (met, errors, durable, digests) = sealed(|| every_call(&mut d, &mut out, &mut c, &mut buf));
    assert!(met > 200 && errors > 200, "{met} {errors}");
    assert!(durable < 200 && digests != 0);
    let n = d.counters();
    assert!(n.misdirected_read() > 0 && n.placed_fail_after() > 0 && n.bit_flip() > 0);
    assert!(d.forced_writes() > 0 && d.forced_dir_changes() > 0);
    assert!(out.len() <= 6);
}
