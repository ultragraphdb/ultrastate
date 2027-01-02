// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Cluster state exploration via `ultrastate_sweep` (`states` and `read`).

use std::collections::BTreeSet;
use std::path::Path;
use ultrastate_sweep::{Covering, CoveringSearch, Model, Property};

use crate::{states_emit, states_read};

pub(crate) const NODE_COUNT: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ClusterState {
pub(crate) nodes: [counter_core::Node; NODE_COUNT],
pub(crate) net: Vec<counter_core::Message>,
    pub(crate) full: Vec<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ClusterAction {
pub(crate) proc: usize,
pub(crate) event: counter_core::Event,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ClusterControl {
pub(crate) nodes: [counter_core::Node; NODE_COUNT],
    pub(crate) full: Vec<i64>,
}

pub(crate) fn initial_state() -> ClusterState {
ClusterState {
nodes: std::array::from_fn(|p| counter_core::init_node(counter_core::Int::try_from(i64::try_from(p).unwrap_or(0)).unwrap_or(0))),
net: Vec::new(),
            full: Vec::new(),
    }
}

pub(crate) fn node_at(nodes: &[counter_core::Node], q: i64) -> counter_core::Node {
let idx = usize::try_from(q).unwrap_or(0).min(1);
nodes[idx]
}

pub(crate) fn concat_set<T: Copy + Ord>(a: &[T], b: &[T]) -> Vec<T> {
let mut out = a.to_vec();
for &item in b {
if let Err(pos) = out.binary_search(&item) {
out.insert(pos, item);
}
}
out
}

pub(crate) fn insert_msg(net: &mut Vec<counter_core::Message>, msg: counter_core::Message) -> bool {
match net.binary_search(&msg) {
Ok(_) => false,
Err(pos) => { net.insert(pos, msg); true }
}
}

fn update_hist_full(sx: &ClusterState, p: i64, ev: counter_core::Event, _res: counter_core::NodeOut) -> Vec<i64> {
    match ev.case() {
counter_core::EventCase::Tick => sx.full.clone(),
counter_core::EventCase::Tell { .. } => if i64::from(node_at(&sx.nodes, p).count()) == 2_i64 { concat_set(&sx.full, &[p]) } else { sx.full.clone() },
counter_core::EventCase::EvFull { .. } => sx.full.clone(),
}
}

pub(crate) fn prop_heard_of_full(sx: &ClusterState) -> bool {
    (0_i64..2_i64).all(|p| (i64::from(node_at(&sx.nodes, p).heard()) == -1_i64) || (i64::from(node_at(&sx.nodes, i64::from(node_at(&sx.nodes, p).heard())).count()) == 2_i64))
}

pub(crate) fn prop_full_is_full(sx: &ClusterState) -> bool {
    (0_i64..2_i64).all(|p| !(sx.full.iter().copied().any(|item| item == p)) || (i64::from(node_at(&sx.nodes, p).count()) == 2_i64))
}

pub(crate) fn local_events() -> Vec<counter_core::Event> {
let mut evs = Vec::new();
    evs.push(counter_core::Event::tick());
    for a0 in (0_i64..=1_i64).filter_map(|x| i8::try_from(x).ok()) {
        if let Some(ev) = counter_core::Event::tell(a0) { evs.push(ev); }
    }
    evs
}

pub(crate) fn msg_to(m: counter_core::Message) -> i64 {
    match m.case() {
        counter_core::MessageCase::Full { to, .. } => i64::from(to),
    }
}

pub(crate) fn still_at(sx: &ClusterState, p: i64, ev: counter_core::Event) -> bool {
let old = node_at(&sx.nodes, p);
let res = counter_core::step(old, ev);
let quiet = res.node() == old && match res.out() { Some(m) => sx.net.binary_search(&m).is_ok(), None => true };
if !quiet { return true; }
if update_hist_full(sx, p, ev, res) != sx.full { return false; }
true
}

pub(crate) fn is_still_state(sx: &ClusterState) -> bool {
let locals = local_events();
for p in 0..NODE_COUNT {
let pi = i64::try_from(p).unwrap_or(0);
for &ev in &locals {
if !still_at(sx, pi, ev) { return false; }
}
for &m in &sx.net {
if msg_to(m) == pi && !still_at(sx, pi, counter_core::Event::of_message(m)) {
return false;
}
}
}
true
}

#[derive(Clone, Debug)]
pub(crate) struct ClusterModel;

impl Model for ClusterModel {
type State = ClusterState;
type Action = ClusterAction;

fn init_states(&self) -> Vec<Self::State> { vec![initial_state()] }

fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>) {
let locals = local_events();
for proc in 0..NODE_COUNT {
let pi = i64::try_from(proc).unwrap_or(0);
for &event in &locals {
actions.push(ClusterAction { proc, event });
}
for &m in &state.net {
if msg_to(m) == pi {
actions.push(ClusterAction { proc, event: counter_core::Event::of_message(m) });
}
}
}
}

fn next_state(&self, last_state: &Self::State, action: Self::Action) -> Option<Self::State> {
let old = last_state.nodes[action.proc];
let res = counter_core::step(old, action.event);
let mut net = last_state.net.clone();
let mut added = false;
if let Some(m) = res.out() { if insert_msg(&mut net, m) { added = true; } }
let pi = i64::try_from(action.proc).unwrap_or(0);
let mut next = last_state.clone();
next.nodes[action.proc] = res.node();
next.net = net;
        next.full = update_hist_full(last_state, pi, action.event, res);
if res.node() == old && !added { return None; }
Some(next)
}

fn properties(&self) -> Vec<Property<Self>> {
vec![
            Property::always("HeardOfFull", |_, s| prop_heard_of_full(s)),
            Property::always("FullIsFull", |_, s| prop_full_is_full(s)),
        ]
}
}

impl Covering for ClusterModel {
type Control = ClusterControl;

fn control(&self, state: &Self::State) -> Self::Control {
ClusterControl {
nodes: state.nodes,
            full: state.full.clone(),
        }
}

fn covers(&self, covering: &Self::State, covered: &Self::State) -> bool {
covered.net.iter().all(|m| covering.net.binary_search(m).is_ok())
}

fn rank(&self, state: &Self::State) -> usize { state.net.len() }

fn is_still(&self, state: &Self::State) -> bool { is_still_state(state) }

fn preserved(&self) -> Vec<&'static str> { vec!["FullIsFull"] }
}

pub(crate) const SEARCH_MODE: &str = "covering";
pub(crate) const CONDITION_LINES: &[&str] = &["conditions Next_covers", "covered FullIsFull FullIsFull_covered", "covered HeardOfFull HeardOfFull_covered"];

pub(crate) fn run_explore() -> Result<(Vec<ClusterState>, String, Vec<String>), String> {
let model = ClusterModel;
    let report = CoveringSearch::new(model.clone()).threads(1).run().map_err(|e| format!("covering search failed: {e}"))?;
report.verify(&model).map_err(|e| format!("covering verify failed: {e}"))?;
println!("{report}");
let raw = report.to_string();
let sweep = strip_sec(&raw);
let violated: Vec<String> = report.violations().iter().map(|(n, _)| (*n).to_owned()).collect();
Ok((report.kept().to_vec(), sweep, violated))
}

fn strip_sec(report: &str) -> String {
let mut lines = Vec::new();
for line in report.lines() {
if let Some(pos) = line.find(", sec=") {
lines.push(line[..pos].to_owned());
} else {
lines.push(line.to_owned());
}
}
lines.join("\n")
}

pub(crate) fn run_states(dir: &Path, per_file: usize) -> Result<(), String> {
let model = ClusterModel;
let (kept, sweep, violated) = run_explore()?;
states_emit::write_all(&model, dir, &kept, per_file, &sweep, &violated)?;
states_read::verify_all(&model, dir, &kept, per_file)
}

pub(crate) fn run_read(dir: &Path, per_file: usize) -> Result<(), String> {
let model = ClusterModel;
let (kept, _sweep, _violated) = run_explore()?;
states_read::verify_all(&model, dir, &kept, per_file)
}

pub(crate) fn eval_truths(sx: &ClusterState) -> Vec<bool> {
let model = ClusterModel;
model.properties().iter().map(|p| p.holds(&model, sx)).collect()
}

pub(crate) fn dedup_successors(model: &ClusterModel, sx: &ClusterState) -> (usize, Vec<(ClusterAction, ClusterState)>) {
let steps = model.next_steps(sx);
let total = steps.len();
let mut seen: BTreeSet<ClusterState> = BTreeSet::new();
let mut unique = Vec::new();
for (act, nxt) in steps {
if seen.insert(nxt.clone()) {
unique.push((act, nxt));
}
}
(total, unique)
}
