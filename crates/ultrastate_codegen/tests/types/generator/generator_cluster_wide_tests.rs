// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The cluster generated from the fixture `WideCluster.tla` against `tla-rs`: an outbox of two
//! messages, local events named `Local`, and history variables over products of ranges that do
//! not start at 0, over `Message`, over the local events, and over a union the cluster defines. A driver compiled against the generated crate,
//! with debug assertions, explores it from `init`; every state's successors equal those `tla-rs`
//! computes, by value and by count, and every claim printed holds. The process holds the
//! fixture's model.
#![cfg(test)]

use std::sync::Arc;

use ultrastate_tla::{Oracle, TlaModel, Value};

#[path = "../../utils_tests/cluster_driver.rs"]
mod cluster_driver;

use cluster_driver::{Explored, compare, drive, edge, fixture};

/// The driver: a breadth-first search from `init` that prints each distinct state as
/// `S <id> <items>` and each successful `next` as `E <from> <to> <both>`, and fails where a
/// claim fails.
const DRIVER: &str = r#"
use std::collections::HashMap;
use wide::{Local, Mark, MessageCase, WideCluster};

fn render(s: &WideCluster) -> String {
    let mut out = Vec::new();
    for n in s.nodes() {
        out.push(format!("N {} {}", n.me(), n.lvl()));
    }
    for m in s.net().iter() {
        let MessageCase::Ping { to, lvl } = m.case();
        out.push(format!("P {to} {lvl}"));
    }
    for (p, set) in s.seen().iter().enumerate() {
        for (a, b, c) in set.iter() {
            out.push(format!("S {p} {a} {b} {c}"));
        }
    }
    for (a, b) in s.levels().iter() {
        out.push(format!("L {a} {b}"));
    }
    for (p, set) in s.got().iter().enumerate() {
        for MessageCase::Ping { to, lvl } in set.iter().map(|m| m.case()) {
            out.push(format!("G {p} {to} {lvl}"));
        }
    }
    for u in s.ups().iter() {
        out.push(format!("U {}", if u == Local::up() { "Up" } else { "Shout" }));
    }
    for m in s.marks().iter() {
        out.push(format!("M {}", if m == Mark::lo() { "Lo" } else { "Hi" }));
    }
    out.join(" ")
}

fn main() {
    let init = WideCluster::init();
    let mut ids: HashMap<WideCluster, usize> = HashMap::from([(init, 0)]);
    let mut order = vec![init];
    let mut i = 0;
    while let Some(s) = order.get(i).copied() {
        println!("S {i} {}", render(&s));
        for a in s.actions() {
            if let Some(t) = s.next(a) {
                let id = *ids.entry(t).or_insert_with(|| {
                    order.push(t);
                    order.len() - 1
                });
                let both = s.nodes() != t.nodes() && s.net() != t.net();
                println!("E {i} {id} {}", u8::from(both));
            }
        }
        assert!(s.shared() && s.apart() && s.fresh() && s.heard() && s.raised() && s.bounded() && s.tuples());
        assert!(s.net().len() <= 9 && s.net().is_empty() == (s.net().len() == 0));
        i += 1;
    }
}
"#;

/// The states the driver printed, by id, as the oracle's values, and each state's successors,
/// each with the times `tla-rs` generates it.
fn parse(oracle: &Oracle, out: &str) -> Explored {
    let (mut states, mut edges) = (Vec::new(), Vec::new());
    for line in out.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        match words.as_slice() {
            ["S", _, items @ ..] => {
                states.push(state(oracle, items));
                edges.push(Vec::new());
            }
            ["E", from, to, both] => edge(&mut edges, from, to, both),
            other => panic!("an unknown line: {other:?}"),
        }
    }
    (states, edges)
}

/// The state the driver printed as `items`, in the order of the variables
/// `nodes, net, seen, levels, got, ups, marks`.
fn state(oracle: &Oracle, items: &[&str]) -> Arc<[Value]> {
    let int = |word: &str| Value::Int(word.parse().unwrap());
    let ping = |to: &str, lvl: &str| {
        oracle.record(vec![
            ("tag", Value::str("Ping")),
            ("to", int(to)),
            ("lvl", int(lvl)),
        ])
    };
    let tagged = |tag: &str| oracle.record(vec![("tag", Value::str(tag))]);
    let (mut nodes, mut net, mut levels) = (Vec::new(), Vec::new(), Vec::new());
    let (mut ups, mut marks) = (Vec::new(), Vec::new());
    let mut seen = [Vec::new(), Vec::new(), Vec::new()];
    let mut got = [Vec::new(), Vec::new(), Vec::new()];
    let mut at = 0;
    while at < items.len() {
        let width = match items[at] {
            "U" | "M" => 2,
            "N" | "P" | "L" => 3,
            "G" => 4,
            "S" => 5,
            other => panic!("an unknown item {other}"),
        };
        match &items[at..at + width] {
            ["N", me, lvl] => {
                nodes.push((
                    int(me),
                    oracle.record(vec![("me", int(me)), ("lvl", int(lvl))]),
                ));
            }
            ["P", to, lvl] => net.push(ping(to, lvl)),
            ["G", p, to, lvl] => got[p.parse::<usize>().unwrap()].push(ping(to, lvl)),
            ["U", tag] => ups.push(tagged(tag)),
            ["M", tag] => marks.push(tagged(tag)),
            ["S", p, a, b, c] => {
                seen[p.parse::<usize>().unwrap()].push(Value::tuple(vec![int(a), int(b), int(c)]));
            }
            ["L", a, b] => levels.push(Value::tuple(vec![int(a), int(b)])),
            other => panic!("an unknown item {other:?}"),
        }
        at += width;
    }
    let per_node = |sets: [Vec<Value>; 3]| {
        let pairs = sets
            .into_iter()
            .enumerate()
            .map(|(p, set)| (Value::Int(p.try_into().unwrap()), oracle.set(set).unwrap()))
            .collect();
        oracle.function(pairs).unwrap()
    };
    Arc::from(vec![
        oracle.function(nodes).unwrap(),
        oracle.set(net).unwrap(),
        per_node(seen),
        oracle.set(levels).unwrap(),
        per_node(got),
        oracle.set(ups).unwrap(),
        oracle.set(marks).unwrap(),
    ])
}

#[test]
fn the_wide_cluster_has_the_successors_of_tla_rs() {
    let model = TlaModel::load(&fixture("WideCluster.cfg")).unwrap();
    let oracle = Oracle::new(&model).unwrap();
    assert_eq!(
        oracle.variables(),
        ["nodes", "net", "seen", "levels", "got", "ups", "marks"]
    );
    for flags in [&[][..], &["--multiple_out_files"][..]] {
        let (out, _crate) = drive("WideCluster.cfg", "wide", DRIVER, flags);
        let (states, edges) = parse(&oracle, &out);
        let (total, doubled) = compare(&oracle, &states, &edges);
        assert_eq!((states.len(), total, doubled), (1835, 6633, 0));
    }
}
