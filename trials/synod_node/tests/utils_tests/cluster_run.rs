// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the nodes of the cluster meet.

use super::{threads, ClusterModel};
use paxos_single::{Message, Node, SynodCluster};
use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};
use synod_node::addressee;
use ultrastate_sweep::CheckerBuilder;

/// Every state of the committed cluster, reduced to what single nodes see of it.
#[derive(Debug, Default)]
pub struct ClusterRun {
    states: usize,
    nodes: HashSet<Node>,
    messages: HashSet<Message>,
    deliveries: HashSet<(Node, Message)>,
}

impl ClusterRun {
    /// The run, explored once for all tests.
    pub fn shared() -> &'static Self {
        static RUN: OnceLock<ClusterRun> = OnceLock::new();
        RUN.get_or_init(Self::explore)
    }

    /// Explores the cluster on every core.
    fn explore() -> Self {
        let found: Arc<Mutex<Self>> = Arc::default();
        let seen = Arc::clone(&found);
        let receipt = CheckerBuilder::new(ClusterModel)
            .threads(threads())
            .observer(move |state: &SynodCluster, _: &[_]| seen.lock().unwrap().see(state))
            .spawn_bfs()
            .join()
            .outcome()
            .unwrap();
        let mut run = std::mem::take(&mut *found.lock().unwrap());
        run.states = receipt.states();
        run
    }

    fn see(&mut self, state: &SynodCluster) {
        self.nodes.extend(state.nodes());
        self.messages.extend(state.net().iter());
        self.deliveries
            .extend(state.net().iter().filter_map(|message| {
                let to = usize::try_from(addressee(message)).ok()?;
                Some((*state.nodes().get(to)?, message))
            }));
    }

    /// The number of the cluster's states.
    pub fn states(&self) -> usize {
        self.states
    }

    /// Every state a single node is in.
    pub fn nodes(&self) -> &HashSet<Node> {
        &self.nodes
    }

    /// Every message sent.
    pub fn messages(&self) -> &HashSet<Message> {
        &self.messages
    }

    /// Every message that can reach its addressee, with the state it finds it in.
    pub fn deliveries(&self) -> &HashSet<(Node, Message)> {
        &self.deliveries
    }
}
