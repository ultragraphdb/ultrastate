// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The core of one node without a program: level 0.

use super::Arrivals;
use paxos_single::{init_node, step, Event, Node};
use ultrastate_sweep::Model;

/// Node `me`, to which the events of `arrivals` happen, and which may restart at any time.
pub struct CoreModel {
    me: i32,
    arrivals: Arrivals,
}

impl CoreModel {
    pub fn new(me: i32, arrivals: Arrivals) -> Self {
        Self { me, arrivals }
    }
}

impl Model for CoreModel {
    type State = Node;
    type Action = Event;

    fn init_states(&self) -> Vec<Node> {
        vec![init_node(self.me)]
    }

    fn actions(&self, node: &Node, actions: &mut Vec<Event>) {
        actions.extend(self.arrivals.at(node));
        actions.push(Event::forget());
    }

    fn next_state(&self, node: &Node, event: Event) -> Option<Node> {
        Some(step(*node, event).node()).filter(|next| next != node)
    }
}
