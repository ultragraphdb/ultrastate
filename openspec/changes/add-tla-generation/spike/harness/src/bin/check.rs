// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Explores the generated Synod cluster and, by mode, checks it against tla-rs.
//!   check plain            count states, time and memory, no oracle
//!   check steps            plus step agreement with SynodPriest's Step
//!   check edges            plus successor sets against SynodCluster's Next
//! Optional: threads (default 8), then a state bound.
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Instant;
use synod_spike_v2::checks;
use synod_spike_v2::cluster::SynodCluster;
use ultrastate_sweep::{CheckerBuilder, Model};

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "plain".into());
    let threads: usize = std::env::args().nth(2).map_or(8, |t| t.parse().expect("threads"));
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let spec = here.join("../../../../../examples/paxos/paxos_simple/spec");
    let lib = spec.join("lib");
    match mode.as_str() {
        "plain" => {}
        "steps" => checks::install_steps(&here.join("tla/PriestOracle.tla"), &here.join("tla/Priest.cfg"), &lib),
        "edges" => checks::install_edges(&spec.join("MCSynodCluster.tla"), &spec.join("MCSynodCluster.cfg"), &lib),
        other => panic!("mode {other}"),
    }
    let start = Instant::now();
    let mut builder = CheckerBuilder::new(SynodCluster).threads(threads);
    if let Some(max) = std::env::args().nth(3) {
        builder = builder.max_states(max.parse().expect("max states"));
    }
    let checker = builder.spawn_bfs().join();
    let receipt = checker.receipt();
    let init = SynodCluster.init_states().len();
    println!("mode {mode}, {threads} threads, {:?}", start.elapsed());
    println!("distinct states {}  (tla-rs: 3085868)", receipt.states());
    println!("steps + initial {}  (tla-rs generated: 15662382)", receipt.steps() + init);
    println!("events {}  depth {}", receipt.events(), receipt.depth());
    println!("discoveries {:?}", checker.discoveries().keys().collect::<Vec<_>>());
    println!(
        "oracle: checked {}  disagreements {}  edges spec {} rust {}",
        checks::CHECKED.load(Ordering::Relaxed),
        checks::DISAGREE.load(Ordering::Relaxed),
        checks::EDGES_SPEC.load(Ordering::Relaxed),
        checks::EDGES_RUST.load(Ordering::Relaxed)
    );
}
