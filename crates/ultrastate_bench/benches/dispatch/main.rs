// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Dispatch through `statechart!` against the same machine written by
//! hand. The machine is `QHsmTst`, the one
//! made to take every topology of a transition, three ways:
//!
//! - `declared`: by `statechart!`;
//! - `by_hand`: in the shape the macro expands to, a `match` a state
//!   that falls through to its parent, with the exits and entries of a
//!   transition walked along the parents;
//! - `flat`: one `match` on the leaf and the signal, with each
//!   transition's actions written out. It is reported, not held to: no
//!   one would keep it up by hand.
//!
//! Every action folds its number into a sum, so the three must end in
//! the same sum and the same leaf, which is checked before anything is
//! measured. Counting (`ultrastate_statechart`'s feature `cover`) must be
//! off when measuring: one build of this bench together with a crate's
//! tests would turn it on.
//!
//!   cargo bench -p ultrastate_bench --bench dispatch

mod by_hand;
mod declared;
mod flat;
mod machine;

pub(crate) use machine::{code, Signal, Tally};

use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use machine::events;
use std::hint::black_box;

fn bench(c: &mut Criterion) {
    let events = events();
    // The three are one machine: the same actions in the same order, and
    // the same leaf, after every event.
    let (mut one, mut two, mut three) = (Tally::default(), Tally::default(), Tally::default());
    let mut declared = declared::start(&mut one);
    let mut by_hand = by_hand::ByHand::start(&mut two);
    let mut flat = flat::Flat::start(&mut three);
    for (at, &signal) in events.iter().enumerate() {
        declared::dispatch(&mut declared, &mut one, signal);
        by_hand.dispatch(&mut two, signal);
        flat.dispatch(&mut three, signal);
        assert_eq!(one, two, "event {at}, {signal:?}: by hand");
        assert_eq!(one, three, "event {at}, {signal:?}: flat");
        assert_eq!(declared::in_s211(declared), by_hand.in_s211());
        assert_eq!(declared::in_s211(declared), flat.in_s211());
    }
    // Counting is off when measuring; a test run only runs each once.
    if ultrastate_statechart::COVER_ON && std::env::args().any(|arg| arg == "--bench") {
        eprintln!(
            "statechart: ultrastate_statechart is built with `cover`: build this bench alone"
        );
        std::process::exit(1);
    }
    let mut g = c.benchmark_group("statechart");
    let _: &mut _ = g.throughput(Throughput::Elements(events.len() as u64));
    let _: &mut _ = g.bench_function("declared", |b| {
        b.iter(|| {
            let mut tally = Tally::default();
            let mut m = declared::start(&mut tally);
            for &signal in &events {
                declared::dispatch(&mut m, &mut tally, black_box(signal));
            }
            black_box(tally.sum)
        });
    });
    let _: &mut _ = g.bench_function("by_hand", |b| {
        b.iter(|| {
            let mut tally = Tally::default();
            let mut m = by_hand::ByHand::start(&mut tally);
            for &signal in &events {
                m.dispatch(&mut tally, black_box(signal));
            }
            black_box(tally.sum)
        });
    });
    let _: &mut _ = g.bench_function("flat", |b| {
        b.iter(|| {
            let mut tally = Tally::default();
            let mut m = flat::Flat::start(&mut tally);
            for &signal in &events {
                m.dispatch(&mut tally, black_box(signal));
            }
            black_box(tally.sum)
        });
    });
    g.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
