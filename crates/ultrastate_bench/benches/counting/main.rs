// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Dispatch on one thread and on eight at once, with counting on
//! (`ultrastate_statechart`'s feature `cover`) or off, as the bench is built.
//! The machine is the `dispatch` bench's `QHsmTst`, declared, with the
//! same 4,096 events. Every thread dispatches all of them; a sample is the
//! time from the threads' common start until the last one is done, so a
//! time on eight threads is what each thread's 4,096 events took while the
//! others dispatched too.
//!
//!   cargo bench -p ultrastate_bench --bench counting --features cover
//!   cargo bench -p ultrastate_bench --bench counting

#[path = "../dispatch/declared.rs"]
mod declared;
#[path = "../dispatch/machine.rs"]
mod machine;

pub(crate) use machine::{code, Signal, Tally};

use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use machine::events;
use std::hint::black_box;
use std::sync::{Barrier, BarrierWaitResult};
use std::time::{Duration, Instant};

/// The threads that count at once.
const THREADS: usize = 8;

/// The machine started, and every event dispatched to it: its sum.
fn run(events: &[Signal]) -> u64 {
    let mut tally = Tally::default();
    let mut m = declared::start(&mut tally);
    for &signal in events {
        declared::dispatch(&mut m, &mut tally, black_box(signal));
    }
    let _: bool = black_box(declared::in_s211(m));
    tally.sum
}

/// `iters` runs on each of `threads` threads started together: the time
/// from their start until the last is done.
fn together(events: &[Signal], threads: usize, iters: u64) -> Duration {
    let start = Barrier::new(threads + 1);
    std::thread::scope(|s| {
        let runs: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let _: BarrierWaitResult = start.wait();
                    for _ in 0..iters {
                        let _: u64 = black_box(run(events));
                    }
                })
            })
            .collect();
        let _: BarrierWaitResult = start.wait();
        let began = Instant::now();
        for r in runs {
            assert!(r.join().is_ok(), "a thread of the bench panicked");
        }
        began.elapsed()
    })
}

fn bench(c: &mut Criterion) {
    let events = events();
    let mut g = c.benchmark_group(if ultrastate_statechart::COVER_ON {
        "counting on"
    } else {
        "counting off"
    });
    let _: &mut _ = g.throughput(Throughput::Elements(events.len() as u64));
    let _: &mut _ = g.bench_function("one thread", |b| {
        b.iter(|| run(&events));
    });
    let _: &mut _ = g.bench_function("eight threads", |b| {
        b.iter_custom(|iters| together(&events, THREADS, iters));
    });
    g.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
