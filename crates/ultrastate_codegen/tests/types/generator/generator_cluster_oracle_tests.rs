// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The cluster generated from the fixture `TinyCluster.tla` against `tla-rs`: a driver compiled
//! against the generated crate, with debug assertions, explores it from `init` and prints each
//! state, its successors and its claims; every state's successors equal those `tla-rs`
//! computes, by value and by count. The process holds the fixture's model.
#![cfg(test)]

use std::sync::Arc;

use ultrastate_tla::{Oracle, TlaModel, Value};

#[path = "../../utils_tests/cluster_driver.rs"]
mod cluster_driver;

use cluster_driver::{Explored, compare, drive, edge, fixture};

/// The driver: a breadth-first search from `init` that prints each distinct state as
/// `S <id> <items>`, each successful `next` as `E <from> <to> <both>`, `both` 1 where the node
/// changes and a new message is sent, and the claims of each state as `C <id> <agreed> <sent>`.
const DRIVER: &str = r#"
use std::collections::HashMap;
use tiny::{MessageCase, TinyCluster};

fn render(s: &TinyCluster) -> String {
    let mut out = Vec::new();
    for n in s.nodes() {
        out.push(format!("N {} {} {}", n.me(), n.v(), u8::from(n.acked())));
    }
    for m in s.net().iter() {
        out.push(match m.case() {
            MessageCase::Push { to, from, v } => format!("P {to} {from} {v}"),
            MessageCase::Ack { to } => format!("A {to}"),
        });
    }
    for (p, h) in s.hist().iter().enumerate() {
        for (a, b) in h.iter() {
            out.push(format!("H {p} {a} {b}"));
        }
    }
    out.join(" ")
}

fn main() {
    let init = TinyCluster::init();
    let mut ids: HashMap<TinyCluster, usize> = HashMap::from([(init, 0)]);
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
        println!("C {i} {} {}", u8::from(s.agreed()), u8::from(s.sent()));
        i += 1;
    }
}
"#;

/// The states the driver printed, by id, as the oracle's values, and each state's successors,
/// each with the times `tla-rs` generates it. Each state's claims are those the test computes
/// from its items.
fn parse(oracle: &Oracle, out: &str) -> Explored {
    let (mut states, mut edges, mut claims) = (Vec::new(), Vec::new(), Vec::new());
    for line in out.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        match words.as_slice() {
            ["S", _, items @ ..] => {
                states.push(state(oracle, items));
                edges.push(Vec::new());
                claims.push(expected_claims(items));
            }
            ["E", from, to, both] => edge(&mut edges, from, to, both),
            ["C", id, agreed, sent] => {
                let id: usize = id.parse().unwrap();
                assert_eq!(claims[id], (*agreed == "1", *sent == "1"), "{line}");
            }
            other => panic!("an unknown line: {other:?}"),
        }
    }
    let agreed: Vec<bool> = claims.iter().map(|(a, _)| *a).collect();
    assert!(agreed.contains(&true) && agreed.contains(&false));
    assert!(claims.iter().all(|(_, sent)| *sent));
    (states, edges)
}

/// `Agreed` and `Sent` of the state the driver printed as `items`: two acknowledged nodes hold
/// the same count, and no node told itself.
fn expected_claims(items: &[&str]) -> (bool, bool) {
    let nodes: Vec<(&str, &str)> = items
        .windows(4)
        .filter(|w| w[0] == "N")
        .map(|w| (w[2], w[3]))
        .collect();
    let agreed = nodes.iter().all(|(v, acked)| {
        nodes
            .iter()
            .all(|(w, other)| *acked == "0" || *other == "0" || v == w)
    });
    let sent = !items.windows(4).any(|w| w == ["P", "0", "0", "1"]);
    (agreed, sent)
}

/// The state the driver printed as `items`, in the order of the variables `nodes, net, hist`.
fn state(oracle: &Oracle, items: &[&str]) -> Arc<[Value]> {
    let int = |word: &str| Value::Int(word.parse().unwrap());
    let (mut nodes, mut net, mut hist) = (Vec::new(), Vec::new(), [Vec::new(), Vec::new()]);
    let mut at = 0;
    while at < items.len() {
        let width = match items[at] {
            "N" | "P" | "H" => 4,
            "A" => 2,
            other => panic!("an unknown item {other}"),
        };
        let item = &items[at..at + width];
        match item {
            ["N", me, v, acked] => {
                let fields = vec![
                    ("me", int(me)),
                    ("v", int(v)),
                    ("acked", Value::Bool(*acked == "1")),
                ];
                nodes.push((int(me), oracle.record(fields)));
            }
            ["P", to, from, v] => net.push(oracle.record(vec![
                ("tag", Value::str("Push")),
                ("to", int(to)),
                ("from", int(from)),
                ("v", int(v)),
            ])),
            ["A", to] => net.push(oracle.record(vec![("tag", Value::str("Ack")), ("to", int(to))])),
            ["H", p, a, b] => {
                hist[p.parse::<usize>().unwrap()].push(Value::tuple(vec![int(a), int(b)]))
            }
            other => panic!("an unknown item {other:?}"),
        }
        at += width;
    }
    let hist = hist
        .into_iter()
        .enumerate()
        .map(|(p, set)| (Value::Int(p.try_into().unwrap()), oracle.set(set).unwrap()))
        .collect();
    Arc::from(vec![
        oracle.function(nodes).unwrap(),
        oracle.set(net).unwrap(),
        oracle.function(hist).unwrap(),
    ])
}

#[test]
fn the_tiny_cluster_has_the_successors_of_tla_rs() {
    let model = TlaModel::load(&fixture("TinyCluster.cfg")).unwrap();
    let oracle = Oracle::new(&model).unwrap();
    assert_eq!(oracle.variables(), ["nodes", "net", "hist"]);
    for flags in [&[][..], &["--multiple_out_files"][..]] {
        let (out, _crate) = drive("TinyCluster.cfg", "tiny", DRIVER, flags);
        let (states, edges) = parse(&oracle, &out);
        let (total, doubled) = compare(&oracle, &states, &edges);
        assert_eq!((states.len(), total, doubled), (612, 2340, 120));
    }
}
