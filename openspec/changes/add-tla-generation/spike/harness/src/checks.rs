// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Agreement with the TLA+ specification, through tla-rs.
//!
//! - Steps: each distinct (node, event) pair the explorer applies is evaluated by the spec's
//!   `Step` and compared through α. Pairs are remembered by 64-bit fingerprint.
//! - Edges: for each expanded cluster state, the spec's successors of α(state) under `Next`
//!   are compared with α of the Rust successors, as sets.
//! One tla-rs model is loaded per process, so a run does one of the two.

use crate::cluster::{Cluster, SynodCluster, cluster_value};
use crate::priest::*;
use crate::priest_value::*;
use dashmap::DashSet;
use std::hash::{BuildHasher, Hash};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use tla_tools_checker::load::{self, Library};
use tla_tools_eval::{Evaluator, bind_model};
use tla_tools_resolve::{DefId, RootName, Spec};
use ultrastate_sweep::Model;

pub enum Oracle {
    Steps { ev: Evaluator, step: DefId, s_first: bool },
    Edges { ev: Evaluator, next: DefId },
}

static ORACLE: OnceLock<Oracle> = OnceLock::new();
static SEEN: OnceLock<DashSet<u64>> = OnceLock::new();
/// A fixed-seed hasher for the pair fingerprints.
static FP: std::hash::BuildHasherDefault<std::collections::hash_map::DefaultHasher> = std::hash::BuildHasherDefault::new();
pub static CHECKED: AtomicUsize = AtomicUsize::new(0);
pub static DISAGREE: AtomicUsize = AtomicUsize::new(0);

fn def_id(spec: &Spec, name: &str) -> DefId {
    match spec.lookup(name) {
        Some(RootName::Def(d)) => d,
        _ => panic!("no definition {name}"),
    }
}

fn evaluator(root: &Path, cfg: &Path, lib: &Path) -> (Evaluator, Arc<Spec>) {
    let dirs = [lib.to_path_buf(), lib.parent().expect("spec dir").to_path_buf(), root.parent().expect("dir").to_path_buf()];
    let library = Library::new(&dirs);
    let loaded = match load::load(root, cfg, &library) {
        Ok(loaded) => loaded,
        Err(e) => panic!("load {}: {e:?}", root.display()),
    };
    let Ok(bound) = bind_model(&loaded.spec, &loaded.config) else { panic!("bind") };
    let spec = Arc::new(loaded.spec);
    (Evaluator::new(spec.clone(), bound.constants).with_overrides(bound.overrides), spec)
}

/// Loads the wrapper `OracleStep == Step(s, e)` over the priest.
pub fn install_steps(root: &Path, cfg: &Path, lib: &Path) {
    let (ev, spec) = evaluator(root, cfg, lib);
    let s_first = spec.variables[0].name.as_str() == "s";
    let step = def_id(&spec, "OracleStep");
    let _ = ORACLE.set(Oracle::Steps { ev, step, s_first });
    let _ = SEEN.set(DashSet::new());
}

/// Loads the cluster model, for its `Next`.
pub fn install_edges(root: &Path, cfg: &Path, lib: &Path) {
    let (ev, spec) = evaluator(root, cfg, lib);
    let names: Vec<&str> = spec.variables.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(names, ["nodes", "net", "votes"], "state layout");
    let next = def_id(&spec, "Next");
    let _ = ORACLE.set(Oracle::Edges { ev, next });
}

fn report(what: &str, detail: String) {
    if DISAGREE.fetch_add(1, Ordering::Relaxed) < 5 {
        eprintln!("DISAGREE ({what}): {detail}");
    }
}

/// Called by `SynodCluster::actions` for each expanded state with its actions.
pub fn on_expand(model: &SynodCluster, state: &Cluster, actions: &[(usize, Event)]) {
    match ORACLE.get() {
        None => {}
        Some(Oracle::Steps { ev, step, s_first }) => {
            let seen = SEEN.get().expect("installed");
            for (p, e) in actions {
                let node = state.nodes[*p];
                let fp = FP.hash_one((node, *e));
                if !seen.insert(fp) {
                    continue;
                }
                let (nv, evv) = (node_value(&node), event_value(e));
                let vars: tla_tools_eval::State =
                    Arc::from(if *s_first { vec![nv, evv] } else { vec![evv, nv] });
                let spec = ev.eval_def(*step, Some(&vars)).expect("Step evaluates");
                let rust = node_out_value(&step_fn(node, *e));
                CHECKED.fetch_add(1, Ordering::Relaxed);
                if !rust.equals(&spec).expect("comparable") {
                    report("step", format!("node {node:?}\n  event {e:?}\n  rust {rust}\n  spec {spec}"));
                }
            }
        }
        Some(Oracle::Edges { ev, next }) => {
            let vars: tla_tools_eval::State = Arc::from(cluster_value(state).to_vec());
            let mut spec_succ: Vec<tla_tools_eval::State> = Vec::new();
            ev.next_states(*next, &vars, &mut |s| {
                spec_succ.push(s);
                Ok(true)
            })
            .expect("Next evaluates");
            let rust_succ: Vec<Cluster> = actions.iter().filter_map(|a| model.next_state(state, *a)).collect();
            // Compared by value: printed records order their fields by symbol interning.
            let rust_vals: Vec<[tla_tools_value::Value; 3]> = rust_succ.iter().map(cluster_value).collect();
            let same = |x: &[tla_tools_value::Value], y: &[tla_tools_value::Value]| {
                x.iter().zip(y).all(|(a, b)| a.equals(b).expect("comparable"))
            };
            let spec_in_rust = spec_succ.iter().all(|sp| rust_vals.iter().any(|r| same(r, sp)));
            let rust_in_spec = rust_vals.iter().all(|r| spec_succ.iter().any(|sp| same(r, sp)));
            let mismatch = (!spec_in_rust || !rust_in_spec || spec_succ.len() != rust_vals.len())
                .then(|| format!("spec {} successors, rust {}; spec within rust {spec_in_rust}, rust within spec {rust_in_spec}", spec_succ.len(), rust_vals.len()));
            EDGES_SPEC.fetch_add(spec_succ.len(), Ordering::Relaxed);
            EDGES_RUST.fetch_add(rust_succ.len(), Ordering::Relaxed);
            CHECKED.fetch_add(1, Ordering::Relaxed);
            if let Some(detail) = mismatch {
                report("edges", format!("state {state:?}\n  {detail}"));
            }
        }
    }
}

pub static EDGES_SPEC: AtomicUsize = AtomicUsize::new(0);
pub static EDGES_RUST: AtomicUsize = AtomicUsize::new(0);

fn step_fn(node: Node, e: Event) -> NodeOut {
    step(node, e)
}

#[allow(dead_code)]
fn _hash_bound<T: Hash>() {}
