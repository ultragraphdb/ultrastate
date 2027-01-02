// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! State transition function `step`, initializer `init_node`, and reachable helpers.

use crate::types::{Event, EventCase, Grant, Node, NodeOut, narrow};

fn fn_free(s: Node, c: i64) -> bool {
    ((i64::from(s.holder) == fn_nil()) || (i64::from(s.holder) == c)) || ((i64::from(s.deadline) + 3_i64) <= i64::from(s.now))
}

fn fn_nil() -> i64 {
    -1_i64
}

fn fn_quiet(s: Node) -> NodeOut {
    NodeOut { node: s, out: None }
}

/// Initial node state matching `InitNode`.
#[must_use]
pub fn init_node() -> Node {
    Node { now: narrow(0_i64), holder: narrow(fn_nil()), deadline: narrow(0_i64) }
}

/// Transition function matching `Step` (single guardless `match` on `Event`).
#[must_use]
pub fn step(s: Node, e: Event) -> NodeOut {
match e {
        Event(EventCase::Tick { time: t }) => if i64::from(s.now) < i64::from(t) && i64::from(s.holder) < 100_i64 { fn_quiet({
let f_now = narrow(i64::from(t));
let mut r = s;
r.now = f_now;
r
}) } else { fn_quiet(s) },
        Event(EventCase::Acquire { client: c }) => if fn_free(s, i64::from(c)) { NodeOut { node: {
let f_holder = narrow(i64::from(c));
let f_deadline = narrow(i64::from(s.now) + 10_i64);
let mut r = s;
r.holder = f_holder;
r.deadline = f_deadline;
r
}, out: Some(Grant { client: narrow(i64::from(c)), until: narrow(i64::from(s.now) + 10_i64) }) } } else { fn_quiet(s) },
        Event(EventCase::Release { client: c }) => if i64::from(s.holder) == i64::from(c) { fn_quiet({
let f_holder = narrow(fn_nil());
let f_deadline = narrow(0_i64);
let mut r = s;
r.holder = f_holder;
r.deadline = f_deadline;
r
}) } else { fn_quiet(s) },
    }
}
