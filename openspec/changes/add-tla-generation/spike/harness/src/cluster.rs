// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The cluster of SynodCluster.tla, by hand, around the generated `step`: priests, `net`
//! (every message ever sent) and `votes` (the history variable), and α of a cluster state.

use crate::priest::*;
use crate::priest_value::*;
use tla_tools_value::Value;
use ultrastate_sweep::{Model, Property};

pub const PRIESTS: usize = PRIEST.len();
const DECREES: i32 = MAX_DECREE + 1;
const NET_WORDS: usize = Message::COUNT.div_ceil(64);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Cluster {
    pub nodes: [Node; PRIESTS],
    /// Bit `m.index()` is the message `m`.
    pub net: [u64; NET_WORDS],
    /// Bit `b * DECREES + d` of priest p's entry is the vote <<b, d>>.
    pub votes: [u8; PRIESTS],
}

fn in_net(net: &[u64; NET_WORDS], m: &Message) -> bool {
    m.index().is_some_and(|i| net[i / 64] >> (i % 64) & 1 == 1)
}

fn to_of(m: &Message) -> i32 {
    match *m {
        Message::NextBallot { to, .. }
        | Message::LastVote { to, .. }
        | Message::BeginBallot { to, .. }
        | Message::Voted { to, .. }
        | Message::Success { to, .. } => i32::from(to),
    }
}

pub struct SynodCluster;

impl SynodCluster {
    pub fn init() -> Cluster {
        // Each message has its own bit: index and from_index are inverse on 0..Message::COUNT.
        for i in 0..Message::COUNT {
            let m = Message::from_index(i).expect("a message at every index below COUNT");
            assert_eq!(m.index(), Some(i), "index inverts from_index");
        }
        assert_eq!(Message::from_index(Message::COUNT), None, "no message from COUNT on");
        Cluster { nodes: PRIEST.map(init_node), net: [0; NET_WORDS], votes: [0; PRIESTS] }
    }
}

impl Model for SynodCluster {
    type State = Cluster;
    type Action = (usize, Event);

    fn init_states(&self) -> Vec<Cluster> {
        vec![Self::init()]
    }

    fn actions(&self, state: &Cluster, actions: &mut Vec<(usize, Event)>) {
        for p in 0..PRIESTS {
            actions.extend(LOCAL_EVENT.iter().map(|e| (p, *e)));
        }
        // The messages in the network: the set bits of `net`, each delivered to its addressee.
        for (w, word) in state.net.iter().enumerate() {
            let mut bits = *word;
            while bits != 0 {
                let i = w * 64 + bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let m = Message::from_index(i).expect("a bit below Message::COUNT");
                actions.push((to_of(&m) as usize, Event::from(m)));
            }
        }
        crate::checks::on_expand(self, state, actions);
    }

    /// Take(p, e): None when the step changes no priest and sends no new message.
    fn next_state(&self, state: &Cluster, (p, e): (usize, Event)) -> Option<Cluster> {
        let before = state.nodes[p];
        let r = step(before, e);
        let fresh = r.out().filter(|m| !in_net(&state.net, m));
        if r.node() == before && fresh.is_none() {
            return None;
        }
        let mut next = state.clone();
        next.nodes[p] = r.node();
        if let Some(m) = fresh {
            let i = m.index().expect("step sends values of Message");
            next.net[i / 64] |= 1 << (i % 64);
        }
        let node = r.node();
        if node.prev_bal() != before.prev_bal() {
            next.votes[p] |= 1 << (node.prev_bal() * DECREES + node.prev_dec());
        }
        Some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always("Consistent", |_, s: &Cluster| {
            let written: Vec<i32> = s.nodes.iter().map(Node::outcome).filter(|o| *o != NO_DECREE).collect();
            written.windows(2).all(|w| w[0] == w[1])
        })]
    }
}

/// Every value of `Message`, in index order.
pub fn messages() -> impl Iterator<Item = Message> {
    (0..Message::COUNT).filter_map(Message::from_index)
}

/// α of a cluster state: <<nodes, net, votes>> as the spec's variables hold them.
pub fn cluster_value(s: &Cluster) -> [Value; 3] {
    let nodes = Value::function(PRIEST.iter().map(|p| (v_int(*p), node_value(&s.nodes[*p as usize]))).collect())
        .expect("a function");
    let net = Value::set(messages().filter(|m| in_net(&s.net, m)).map(|m| message_value(&m)).collect()).expect("a set");
    let votes = Value::function(
        PRIEST
            .iter()
            .map(|p| {
                let pairs: Vec<Value> = (0..=MAX_BALLOT)
                    .flat_map(|b| (0..DECREES).map(move |d| (b, d)))
                    .filter(|(b, d)| s.votes[*p as usize] >> (b * DECREES + d) & 1 == 1)
                    .map(|(b, d)| Value::tuple(vec![v_int(b), v_int(d)]))
                    .collect();
                (v_int(*p), Value::set(pairs).expect("a set"))
            })
            .collect(),
    )
    .expect("a function");
    [nodes, net, votes]
}
