// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The events that may reach a node.

use super::ClusterRun;
use paxos_single::{Event, Message, MessageCase, Node, LOCAL_EVENT};
use std::collections::HashMap;

/// Which events may happen to one node, the restart left out. Each choice allows every local
/// event in every state; they differ in the messages.
#[derive(Clone, Debug)]
pub enum Arrivals {
    /// The same events whatever the node's state.
    Always(Vec<Event>),
    /// For each state of the node, the events that happen to it somewhere in the cluster. While
    /// every node keeps the rules, the group behaves as the cluster does, so no other event can
    /// come first.
    InState(HashMap<Node, Vec<Event>>),
}

impl Arrivals {
    /// Every message addressed to `me`, whether or not a node could have sent it.
    pub fn anything(me: i32) -> Self {
        Self::of(me, (0..Message::COUNT).filter_map(Message::from_index))
    }

    /// Every message to `me` that some node sends in some state of the cluster.
    pub fn sendable(me: i32, cluster: &ClusterRun) -> Self {
        Self::of(me, cluster.messages().iter().copied())
    }

    /// In each state of `me`, the messages that reach it in that state in the cluster.
    pub fn in_cluster(me: i32, cluster: &ClusterRun) -> Self {
        let mut events: HashMap<Node, Vec<Event>> = cluster
            .nodes()
            .iter()
            .filter(|n| n.me() == me)
            .map(|n| (*n, local_events().collect()))
            .collect();
        for (node, message) in cluster.deliveries() {
            if let Some(list) = events.get_mut(node) {
                list.push(Event::from(*message));
            }
        }
        for list in events.values_mut() {
            list.sort_unstable();
        }
        Self::InState(events)
    }

    /// The events that may happen to `node`.
    pub fn at(&self, node: &Node) -> &[Event] {
        match self {
            Self::Always(events) => events,
            Self::InState(events) => events.get(node).map_or(&[], Vec::as_slice),
        }
    }

    fn of(me: i32, messages: impl Iterator<Item = Message>) -> Self {
        let mut events: Vec<Event> = messages
            .filter(|m| addressee(*m) == me)
            .map(Event::from)
            .chain(local_events())
            .collect();
        events.sort_unstable();
        Self::Always(events)
    }
}

/// The local events but the restart.
fn local_events() -> impl Iterator<Item = Event> {
    LOCAL_EVENT.into_iter().filter(|e| *e != Event::forget())
}

/// The node `m` is addressed to.
pub fn addressee(m: Message) -> i32 {
    match m.case() {
        MessageCase::NextBallot { to, .. }
        | MessageCase::LastVote { to, .. }
        | MessageCase::BeginBallot { to, .. }
        | MessageCase::Voted { to, .. }
        | MessageCase::Success { to, .. } => i32::from(to),
    }
}
