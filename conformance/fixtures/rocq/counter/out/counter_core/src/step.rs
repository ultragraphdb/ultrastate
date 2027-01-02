// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! State transition function `step`, initializer `init_node`, and reachable helpers.

use crate::types::{Event, EventCase, Int, Message, MessageCase, Node, NodeOut, narrow};

fn fn_nil() -> i64 {
    -1_i64
}

fn fn_quiet(s: Node) -> NodeOut {
    NodeOut { node: s, out: None }
}

fn fn_send(s: Node, m: Message) -> NodeOut {
    NodeOut { node: s, out: Some(m) }
}

/// Initial node state matching `InitNode`.
#[must_use]
pub fn init_node(p: Int) -> Node {
    Node { me: narrow(i64::from(p)), count: narrow(0_i64), heard: narrow(fn_nil()) }
}

/// Transition function matching `Step` (single guardless `match` on `Event`).
#[must_use]
pub fn step(s: Node, e: Event) -> NodeOut {
match e {
        Event(EventCase::Tick) => if i64::from(s.count) < 2_i64 { fn_quiet({
let f_count = narrow(i64::from(s.count) + 1_i64);
let mut r = s;
r.count = f_count;
r
}) } else { fn_quiet(s) },
        Event(EventCase::Tell { server: e_server }) => if i64::from(s.count) == 2_i64 { fn_send(s, Message(MessageCase::Full { to: narrow(i64::from(e_server)), from: narrow(i64::from(s.me)) })) } else { fn_quiet(s) },
        Event(EventCase::EvFull { to: _, from: e_from }) => if i64::from(s.heard) == fn_nil() { fn_quiet({
let f_heard = narrow(i64::from(e_from));
let mut r = s;
r.heard = f_heard;
r
}) } else { fn_quiet(s) },
    }
}
