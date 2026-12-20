// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use paxos_single::{step, Event, Int, MessageCase, Node, Status, VoteSlot};

fn z(x: Int) -> i32 { i32::from(x) }
fn st(s: Status) -> i32 { match s { Status::Idle => 0, Status::Trying => 1, Status::Polling => 2 } }
fn enc(n: &Node) -> String {
    let pv: Vec<String> = n.prev_votes().iter().map(|v| format!("{},{},{}", v.got() as i32, v.bal(), v.dec())).collect();
    format!("{},{},{},{},{},{},{},{},{},{},{}", n.me(), n.outcome(), n.last_tried(), n.prev_bal(), n.prev_dec(),
            n.next_bal(), st(n.status()), pv.join(","), n.quorum(), n.voters(), n.decree())
}

fn main() {
    let mut ev: Vec<(Event, String)> = Vec::new();
    for b in 0..=1 { ev.push((Event::try_new_ballot(b).unwrap(), format!("0,{b}"))); }
    for t in 0..=2 { ev.push((Event::send_next_ballot(t).unwrap(), format!("1,{t}"))); }
    for t in 0..=2 { ev.push((Event::send_begin_ballot(t).unwrap(), format!("2,{t}"))); }
    for t in 0..=2 { ev.push((Event::send_success(t).unwrap(), format!("3,{t}"))); }
    for q in 0u8..8 { for d in 0..=1 { ev.push((Event::start_polling(q, d).unwrap(), format!("4,{q},{d}"))); } }
    ev.push((Event::send_last_vote(), "5".into()));
    ev.push((Event::send_voted(), "6".into()));
    ev.push((Event::succeed(), "7".into()));
    ev.push((Event::forget(), "8".into()));
    for t in 0..=2 { for b in 0..=1 { ev.push((Event::next_ballot(t, b).unwrap(), format!("9,{t},{b}"))); } }
    for t in 0..=2 { for b in 0..=1 { for p in 0..=2 { for vb in -1..=1 { for vd in -1..=1 {
        ev.push((Event::last_vote(t, b, p, vb, vd).unwrap(), format!("10,{t},{b},{p},{vb},{vd}")));
    }}}}}
    for t in 0..=2 { for b in 0..=1 { for d in 0..=1 { ev.push((Event::begin_ballot(t, b, d).unwrap(), format!("11,{t},{b},{d}"))); } } }
    for t in 0..=2 { for b in 0..=1 { for p in 0..=2 { ev.push((Event::voted(t, b, p).unwrap(), format!("12,{t},{b},{p}"))); } } }
    for t in 0..=2 { for d in 0..=1 { ev.push((Event::success(t, d).unwrap(), format!("13,{t},{d}"))); } }
    let text = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for line in text.lines() {
        let v: Vec<i32> = line.split_whitespace().map(|x| x.parse().unwrap()).collect();
        let slot = |i: usize| VoteSlot::try_new(v[i] == 1, v[i + 1], v[i + 2]).unwrap();
        let status = [Status::Idle, Status::Trying, Status::Polling][v[6] as usize];
        let s = Node::try_new(v[0], v[1], v[2], v[3], v[4], v[5], status, [slot(7), slot(10), slot(13)],
                              v[16] as u8, v[17] as u8, v[18]).unwrap();
        for (e, code) in &ev {
            let r = step(s, *e);
            let out = match r.out() { None => String::new(), Some(m) => match m.case() {
                MessageCase::NextBallot { to, b } => format!("9,{},{}", z(to), z(b)),
                MessageCase::LastVote { to, b, pst, vbal, vdec } => format!("10,{},{},{},{},{}", z(to), z(b), z(pst), z(vbal), z(vdec)),
                MessageCase::BeginBallot { to, b, d } => format!("11,{},{},{}", z(to), z(b), z(d)),
                MessageCase::Voted { to, b, pst } => format!("12,{},{},{}", z(to), z(b), z(pst)),
                MessageCase::Success { to, d } => format!("13,{},{}", z(to), z(d)),
            }};
            println!("{} {} -> {} [{}]", enc(&s), code, enc(&r.node()), out);
        }
    }
}
