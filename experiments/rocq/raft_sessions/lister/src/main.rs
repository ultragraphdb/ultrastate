// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use raft_sessions::{step, Event, Int, MessageCase, Node};

fn z(x: Int) -> i32 { i32::from(x) }

fn main() {
    let tables: Vec<[i32; 2]> = vec![[0, 0], [0, 1], [1, 0], [1, 1]];
    let mut events: Vec<(Event, String)> = Vec::new();
    for c in 0..=1 { events.push((Event::apply(c, 1).unwrap(), format!("0,{c},1,0,0"))); }
    for to in 0..=1 { events.push((Event::ship(to).unwrap(), format!("1,{to},0,0,0"))); }
    events.push((Event::restart(), "2,0,0,0,0".into()));
    for to in 0..=1 { for at in 0..=2 { for t in &tables {
        let l = [Int::try_from(t[0]).unwrap(), Int::try_from(t[1]).unwrap()];
        events.push((Event::snapshot(to, at, l).unwrap(), format!("3,{to},{at},{},{}", t[0], t[1])));
    }}}
    for me in 0..=1 { for at in 0..=2 { for t in &tables { for run in [false, true] {
        let l = [Int::try_from(t[0]).unwrap(), Int::try_from(t[1]).unwrap()];
        let s = Node::try_new(me, at, l, run).unwrap();
        for (e, code) in &events {
            let r = step(s, *e);
            let n = r.node();
            let out: Vec<String> = r.out().iter().map(|m| match m.case() {
                MessageCase::Snapshot { to, at, last } => format!("3,{},{},{},{}", z(to), z(at), z(last[0]), z(last[1])),
            }).collect();
            println!("{me},{at},{},{},{} {code} -> {},{},{},{},{} [{}]", t[0], t[1], run as i32,
                n.me(), n.at(), z(n.last()[0]), z(n.last()[1]), n.run() as i32, out.join(";"));
        }
    }}}}
}
