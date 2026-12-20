// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use raft_transfer::{step, Event, EventCase, MessageCase, Node};

fn b(x: bool) -> i32 { i32::from(x) }

fn main() {
    let mut events: Vec<(Event, [i32; 3])> = Vec::new();
    for t in 0..=2 { for l in [false, true] { events.push((Event::raft(t, l).unwrap(), [0, t, b(l)])); } }
    for s in 0..=1 { events.push((Event::transfer(s).unwrap(), [1, s, 0])); }
    for s in 0..=1 { events.push((Event::holds(s).unwrap(), [2, s, 0])); }
    events.push((Event::abort(), [3, 0, 0]));
    events.push((Event::restart(), [4, 0, 0]));
    for to in 0..=1 { for t in 0..=2 { events.push((Event::timeout_now(to, t).unwrap(), [5, to, t])); } }
    let _ = |c: EventCase| c;
    for me in 0..=1 { for term in 0..=2 { for leads in [false, true] { for target in -1..=1 { for stand in [false, true] {
        let s = Node::try_new(me, term, leads, target, stand).unwrap();
        for (e, code) in &events {
            let r = step(s, *e);
            let n = r.node();
            let out = match r.out() {
                None => "-".to_string(),
                Some(m) => match m.case() { MessageCase::TimeoutNow { to, term } => format!("{},{}", i32::from(to), i32::from(term)) },
            };
            println!("{},{},{},{},{} {},{},{} -> {},{},{},{},{} {}",
                me, term, b(leads), target, b(stand), code[0], code[1], code[2],
                n.me(), n.term(), b(n.leads()), n.target(), b(n.stand()), out);
        }
    }}}}}
}
