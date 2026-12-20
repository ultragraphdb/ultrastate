// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use vsr::{step, Event, Int, IntSeq1, MessageCase, Node, Status};

fn z(x: Int) -> i32 { i32::from(x) }
fn st(s: Status) -> i32 { match s { Status::Normal => 0, Status::ViewChange => 1, Status::Recovering => 2 } }
fn lg(l: IntSeq1) -> String { let v: Vec<String> = l.iter().map(|x| x.to_string()).collect();
    if v.is_empty() { "0".into() } else { format!("{},{}", v.len(), v.join(",")) } }
fn enc(n: &Node) -> String {
    let a = n.acked();
    format!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}", n.me(), n.nonce(), n.view(), st(n.status()),
            lg(n.log()), n.commit(), n.last_normal(), z(a[0]), z(a[1]), z(a[2]), n.svc_from(), n.dvc_from(),
            lg(n.dvc_log()), n.dvc_normal(), n.dvc_commit(), n.rec_from(), n.rec_view(), lg(n.rec_log()), n.rec_commit())
}
struct P<'a> { v: &'a [i32], i: usize }
impl P<'_> {
    fn n(&mut self) -> i32 { self.i += 1; self.v[self.i - 1] }
    fn l(&mut self) -> IntSeq1 { let k = self.n() as usize; let items: Vec<i32> = (0..k).map(|_| self.n()).collect();
        IntSeq1::try_from_items(items).unwrap() }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let read = |p: &str| -> Vec<Vec<i32>> { std::fs::read_to_string(p).unwrap().lines()
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect()).collect() };
    let ev: Vec<(Event, String)> = read(&a[2]).into_iter().map(|e| {
        let mut p = P { v: &e, i: 1 };
        let x = match e[0] {
            10 => Event::client_request(p.n()).unwrap(),
            11 => Event::timeout(), 12 => Event::send_commit(), 13 => Event::send_do_view_change(), 14 => Event::crash(),
            20 => { let (t, v, op, n, k) = (p.n(), p.n(), p.n(), p.n(), p.n()); Event::prepare(t, v, op, n, k).unwrap() }
            21 => { let (t, v, n, i) = (p.n(), p.n(), p.n(), p.n()); Event::prepare_ok(t, v, n, i).unwrap() }
            22 => { let (t, v, k) = (p.n(), p.n(), p.n()); Event::commit(t, v, k).unwrap() }
            23 => { let (t, v, i) = (p.n(), p.n(), p.n()); Event::start_view_change(t, v, i).unwrap() }
            24 => { let (t, v) = (p.n(), p.n()); let l = p.l(); let (vn, k, i) = (p.n(), p.n(), p.n());
                    Event::do_view_change(t, v, l, vn, k, i).unwrap() }
            25 => { let (t, v) = (p.n(), p.n()); let l = p.l(); let k = p.n(); Event::start_view(t, v, l, k).unwrap() }
            26 => { let (t, i, x) = (p.n(), p.n(), p.n()); Event::recovery(t, i, x).unwrap() }
            _ => { let (t, v, x) = (p.n(), p.n(), p.n()); let l = p.l(); let (k, j) = (p.n(), p.n());
                   Event::recovery_response(t, v, x, l, k, j).unwrap() }
        };
        (x, e.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","))
    }).collect();
    for v in read(&a[1]) {
        let mut p = P { v: &v, i: 0 };
        let (me, nonce, view) = (p.n(), p.n(), p.n());
        let status = [Status::Normal, Status::ViewChange, Status::Recovering][p.n() as usize];
        let log = p.l(); let (commit, ln) = (p.n(), p.n());
        let acked = [p.n() as Int, p.n() as Int, p.n() as Int];
        let (svc, dvc) = (p.n() as u8, p.n() as u8); let dl = p.l(); let (dn, dc, rf, rv) = (p.n(), p.n(), p.n() as u8, p.n());
        let rl = p.l(); let rc = p.n();
        let s = Node::try_new(me, nonce, view, status, log, commit, ln, acked, svc, dvc, dl, dn, dc, rf, rv, rl, rc).unwrap();
        for (e, code) in &ev {
            let r = step(s, *e);
            let out: Vec<String> = r.out().iter().map(|m| match m.case() {
                MessageCase::Prepare { to, v, op, n, k } => format!("20,{},{},{},{},{}", z(to), z(v), z(op), z(n), z(k)),
                MessageCase::PrepareOk { to, v, n, i } => format!("21,{},{},{},{}", z(to), z(v), z(n), z(i)),
                MessageCase::Commit { to, v, k } => format!("22,{},{},{}", z(to), z(v), z(k)),
                MessageCase::StartViewChange { to, v, i } => format!("23,{},{},{}", z(to), z(v), z(i)),
                MessageCase::DoViewChange { to, v, l, vn, k, i } => format!("24,{},{},{},{},{},{}", z(to), z(v), lg(l), z(vn), z(k), z(i)),
                MessageCase::StartView { to, v, l, k } => format!("25,{},{},{},{}", z(to), z(v), lg(l), z(k)),
                MessageCase::Recovery { to, i, x } => format!("26,{},{},{}", z(to), z(i), z(x)),
                MessageCase::RecoveryResponse { to, v, x, l, k, j } => format!("27,{},{},{},{},{},{}", z(to), z(v), z(x), lg(l), z(k), z(j)),
            }).collect();
            println!("{} {} -> {} [{}]", enc(&s), code, enc(&r.node()), out.join(","));
        }
    }
}
