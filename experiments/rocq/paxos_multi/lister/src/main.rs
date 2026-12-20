// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use paxos_multi::{step, Event, Int, MessageCase, Node, Status, Vote};

fn z(x: Int) -> i32 { i32::from(x) }
fn st(s: Status) -> i32 { match s { Status::Idle => 0, Status::Trying => 1, Status::Polling => 2 } }
fn enc(n: &Node) -> String {
    let (o, pb, pd, mv, d, v) = (n.outcome(), n.prev_bal(), n.prev_dec(), n.max_vote(), n.decree(), n.voters());
    format!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}", n.me(), z(o[0]), z(o[1]), n.last_tried(),
            n.next_bal(), z(pb[0]), z(pb[1]), z(pd[0]), z(pd[1]), st(n.status()), n.senders(), mv[0].bal(), mv[0].dec(),
            mv[1].bal(), mv[1].dec(), n.quorum(), z(d[0]), z(d[1]), v[0], v[1])
}
fn vote(b: i32, d: i32) -> Vote { Vote::try_new(b, d).unwrap() }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let read = |p: &str| -> Vec<Vec<i32>> { std::fs::read_to_string(p).unwrap().lines()
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect()).collect() };
    let ev: Vec<(Event, String)> = read(&a[2]).into_iter().map(|e| {
        let i = |k: usize| e[k] as Int;
        let x = match e[0] {
            0 => Event::try_new_ballot(e[1]).unwrap(),
            1 => Event::propose(e[1], e[2]).unwrap(),
            2 => Event::forget(),
            9 => Event::next_ballot(e[1], e[2], e[3]).unwrap(),
            10 => Event::last_vote(e[1], e[2], e[3], [vote(e[4], e[5]), vote(e[6], e[7])], [i(8), i(9)]).unwrap(),
            11 => Event::begin_ballot(e[1], e[2], e[3] as u8, e[4], e[5]).unwrap(),
            12 => Event::voted(e[1], e[2], e[3], e[4]).unwrap(),
            _ => Event::success(e[1], e[2], e[3]).unwrap(),
        };
        (x, e.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","))
    }).collect();
    for v in read(&a[1]) {
        let i = |k: usize| v[k] as Int;
        let status = [Status::Idle, Status::Trying, Status::Polling][v[9] as usize];
        let s = Node::try_new(v[0], [i(1), i(2)], v[3], v[4], [i(5), i(6)], [i(7), i(8)], status, v[10] as u8,
                              [vote(v[11], v[12]), vote(v[13], v[14])], v[15] as u8, [i(16), i(17)],
                              [v[18] as u8, v[19] as u8]).unwrap();
        for (e, code) in &ev {
            let r = step(s, *e);
            let out: Vec<String> = r.out().iter().map(|m| match m.case() {
                MessageCase::NextBallot { to, b, n } => format!("9,{},{},{}", z(to), z(b), z(n)),
                MessageCase::LastVote { to, b, pst, vote, known } => format!("10,{},{},{},{},{},{},{},{},{}", z(to), z(b), z(pst),
                    vote[0].bal(), vote[0].dec(), vote[1].bal(), vote[1].dec(), z(known[0]), z(known[1])),
                MessageCase::BeginBallot { to, b, q, num, d } => format!("11,{},{},{},{},{}", z(to), z(b), q, z(num), z(d)),
                MessageCase::Voted { to, b, num, pst } => format!("12,{},{},{},{}", z(to), z(b), z(num), z(pst)),
                MessageCase::Success { to, num, d } => format!("13,{},{},{}", z(to), z(num), z(d)),
            }).collect();
            println!("{} {} -> {} [{}]", enc(&s), code, enc(&r.node()), out.join(","));
        }
    }
}
