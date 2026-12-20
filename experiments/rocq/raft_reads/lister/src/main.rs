// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use raft_reads::{step, Event, MessageCase, Node};

fn main() {
    let mut events: Vec<(Event, String)> = Vec::new();
    for t in 0..=1 { for r in 0..=1 { events.push((Event::raft(t, r).unwrap(), format!("0,{t},{r},0,0"))); } }
    events.push((Event::ask(), "1,0,0,0,0".into()));
    events.push((Event::restart(), "2,0,0,0,0".into()));
    for to in 0..=2 { for fr in 0..=2 { for t in 0..=1 { for rd in 0..=1 {
        events.push((Event::check(to, fr, t, rd).unwrap(), format!("3,{to},{fr},{t},{rd}")));
        events.push((Event::answer(to, fr, t, rd).unwrap(), format!("4,{to},{fr},{t},{rd}")));
    }}}}
    for me in 0..=2 { for term in 0..=1 { for ready in 0..=1 { for sent in 0..=1 { for done in 0..=1 { for index in 0..=1 { for ans in 0u8..8 {
        let s = Node::try_new(me, term, ready, sent, done, index, ans).unwrap();
        for (e, code) in &events {
            let r = step(s, *e);
            let n = r.node();
            let out: Vec<String> = r.out().iter().map(|m| match m.case() {
                MessageCase::Check { to, from, term, read } => format!("3,{},{},{},{}", i32::from(to), i32::from(from), i32::from(term), i32::from(read)),
                MessageCase::Answer { to, from, term, read } => format!("4,{},{},{},{}", i32::from(to), i32::from(from), i32::from(term), i32::from(read)),
            }).collect();
            println!("{me},{term},{ready},{sent},{done},{index},{ans} {code} -> {},{},{},{},{},{},{} [{}]",
                n.me(), n.term(), n.ready(), n.sent(), n.done(), n.index(), n.answers(), out.join(";"));
        }
    }}}}}}}
}
