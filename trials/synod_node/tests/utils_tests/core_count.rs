// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The counts of level 0.

use super::{threads, Arrivals, CoreModel};
use paxos_single::{step, Node};
use std::collections::HashSet;
use std::fmt;
use std::sync::{Arc, Mutex};
use ultrastate_sweep::{CheckerBuilder, SweepError};

/// The fields of a node that must survive a crash.
type Stored = [i32; 5];

/// What one node can come to when any event may reach it, and what its program has to store.
pub struct CoreCount {
    nodes: HashSet<Node>,
    pairs: usize,
    storing: usize,
    sending: usize,
    records: usize,
    stores: usize,
}

impl CoreCount {
    /// Counts node `me` on every core, or names the bound when it has more than `most` nodes.
    pub fn of(me: i32, arrivals: &Arrivals, most: usize) -> Result<Self, SweepError> {
        let found = Arc::new(Mutex::new(HashSet::new()));
        let seen = Arc::clone(&found);
        let observer = move |node: &Node, _: &[_]| {
            let _new: bool = seen.lock().unwrap().insert(*node);
        };
        let _receipt = CheckerBuilder::new(CoreModel::new(me, arrivals.clone()))
            .threads(threads())
            .max_states(most)
            .observer(observer)
            .spawn_bfs()
            .join()
            .outcome()?;
        let nodes = found.lock().unwrap().clone();
        Ok(Self::tally(arrivals, nodes))
    }

    fn tally(arrivals: &Arrivals, nodes: HashSet<Node>) -> Self {
        let (mut pairs, mut storing, mut sending) = (0, 0, 0);
        let mut stores = HashSet::new();
        for node in &nodes {
            for event in arrivals.at(node) {
                pairs += 1;
                let after = step(*node, *event);
                sending += usize::from(after.out().is_some());
                if stored(node) != stored(&after.node()) {
                    storing += 1;
                    let _new: bool = stores.insert((stored(node), after.node(), after.out()));
                }
            }
        }
        Self {
            pairs,
            storing,
            sending,
            records: nodes.iter().map(stored).collect::<HashSet<_>>().len(),
            stores: stores.len(),
            nodes,
        }
    }

    /// The nodes found.
    pub fn nodes(&self) -> &HashSet<Node> {
        &self.nodes
    }

    /// Pairs of a node and an event, the restart left out.
    pub fn pairs(&self) -> usize {
        self.pairs
    }
}

impl fmt::Display for CoreCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} nodes, {} pairs of node and event; {} pairs change a stored field, {} send; {} \
             records, {} different stores",
            self.nodes.len(),
            self.pairs,
            self.storing,
            self.sending,
            self.records,
            self.stores,
        )
    }
}

fn stored(node: &Node) -> Stored {
    [
        node.outcome(),
        node.last_tried(),
        node.prev_bal(),
        node.prev_dec(),
        node.next_bal(),
    ]
}
