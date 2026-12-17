// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The events that may reach a node.

use super::ClusterRun;
use paxos_single::{Event, Node, LOCAL_EVENT};
use std::collections::HashMap;

/// For each state of one node, the events that happen to it somewhere in the cluster, the restart
/// left out. While every node keeps the rules, the group behaves as the cluster does, so no other
/// event can come first.
#[derive(Clone, Debug)]
pub struct Arrivals(HashMap<Node, Vec<Event>>);

impl Arrivals {
    /// In each state of `me`, every local event and the messages that reach it in that state.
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
        Self(events)
    }

    /// The events that may happen to `node`.
    pub fn at(&self, node: &Node) -> &[Event] {
        self.0.get(node).map_or(&[], Vec::as_slice)
    }
}

/// The local events but the restart.
fn local_events() -> impl Iterator<Item = Event> {
    LOCAL_EVENT.into_iter().filter(|e| *e != Event::forget())
}
