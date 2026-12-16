// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The oracle of the Synod cluster, and its values written out field by field.

use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, OnceLock};

use ultrastate_tla::{Oracle, Value, ValueKey};

use crate::utils_tests::synod_model;

/// The oracle of the Synod model: 3 priests, ballots 0–1, decrees 0–1.
pub fn synod_oracle() -> &'static Oracle {
    static ORACLE: OnceLock<Oracle> = OnceLock::new();
    ORACLE.get_or_init(|| Oracle::new(synod_model()).unwrap())
}

/// A priest's state, field by field; -1 is `NoBallot` and `NoDecree`.
#[derive(Clone)]
pub struct Priest {
    pub me: i32,
    pub outcome: i32,
    pub last_tried: i32,
    pub prev_bal: i32,
    pub prev_dec: i32,
    pub next_bal: i32,
    pub status: &'static str,
    /// Per priest: got, bal, dec.
    pub prev_votes: [(bool, i32, i32); 3],
    pub quorum: Vec<i32>,
    pub voters: Vec<i32>,
    pub decree: i32,
}

impl Priest {
    /// `InitNode(me)`.
    pub fn initial(me: i32) -> Self {
        Self {
            me,
            outcome: -1,
            last_tried: -1,
            prev_bal: -1,
            prev_dec: -1,
            next_bal: -1,
            status: "idle",
            prev_votes: [(false, -1, -1); 3],
            quorum: Vec::new(),
            voters: Vec::new(),
            decree: -1,
        }
    }

    /// The record, its fields written in the order `Node` declares them.
    pub fn value(&self) -> Value {
        let oracle = synod_oracle();
        let slot = |(got, bal, dec): (bool, i32, i32)| {
            oracle.record(vec![
                ("got", Value::Bool(got)),
                ("bal", Value::Int(bal)),
                ("dec", Value::Int(dec)),
            ])
        };
        let votes = (0..3)
            .zip(self.prev_votes)
            .map(|(p, s)| (Value::Int(p), slot(s)));
        oracle.record(vec![
            ("me", Value::Int(self.me)),
            ("outcome", Value::Int(self.outcome)),
            ("lastTried", Value::Int(self.last_tried)),
            ("prevBal", Value::Int(self.prev_bal)),
            ("prevDec", Value::Int(self.prev_dec)),
            ("nextBal", Value::Int(self.next_bal)),
            ("status", Value::str(self.status)),
            ("prevVotes", oracle.function(votes.collect()).unwrap()),
            ("quorum", ints(&self.quorum)),
            ("voters", ints(&self.voters)),
            ("decree", Value::Int(self.decree)),
        ])
    }
}

/// The set of `values`.
pub fn ints(values: &[i32]) -> Value {
    synod_oracle()
        .set(values.iter().map(|v| Value::Int(*v)).collect())
        .unwrap()
}

/// The event or message `[tag |-> tag, field |-> value, ...]`.
pub fn event(tag: &str, fields: &[(&'static str, i32)]) -> Value {
    let mut all = vec![("tag", Value::str(tag))];
    all.extend(
        fields
            .iter()
            .map(|(name, value)| (*name, Value::Int(*value))),
    );
    synod_oracle().record(all)
}

/// `Quiet(node)`: the node, no message.
pub fn quiet(node: &Priest) -> Value {
    synod_oracle().record(vec![
        ("node", node.value()),
        ("out", Value::tuple(Vec::new())),
    ])
}

/// `Send(node, message)`.
pub fn send(node: &Priest, message: Value) -> Value {
    synod_oracle().record(vec![
        ("node", node.value()),
        ("out", Value::tuple(vec![message])),
    ])
}

/// The field `name` of the record `value`.
pub fn field(value: &Value, name: &str) -> Value {
    let Value::Func(record) = value else {
        panic!("{value} is not a record")
    };
    let at = record
        .keys
        .iter()
        .position(|key| matches!(key, Value::Str(key) if key.as_str() == name))
        .unwrap_or_else(|| panic!("{value} has no field {name}"));
    record.values[at].clone()
}

/// Whether `a` and `b` are equal by `tla-rs`'s equality.
pub fn same(a: &Value, b: &Value) -> bool {
    a.equals(b).unwrap()
}

/// The first `count` distinct states a breadth-first search over `Next` reaches, by the oracle.
#[expect(
    clippy::mutable_key_type,
    reason = "a ValueKey hashes by a fingerprint fixed when it is built"
)]
pub fn reachable(count: usize) -> Vec<Arc<[Value]>> {
    let oracle = synod_oracle();
    let mut queue: VecDeque<Arc<[Value]>> = oracle.init_states().unwrap().into();
    let key = |state: &Arc<[Value]>| ValueKey::new(Value::tuple(state.to_vec())).unwrap();
    let mut seen: HashSet<ValueKey> = queue.iter().map(key).collect();
    let mut states: Vec<Arc<[Value]>> = queue.iter().cloned().collect();
    while states.len() < count
        && let Some(state) = queue.pop_front()
    {
        for next in oracle.successors(&state).unwrap() {
            if states.len() < count && seen.insert(key(&next)) {
                states.push(next.clone());
                queue.push_back(next);
            }
        }
    }
    states
}

/// The first `count` distinct pairs of a priest's state and an event it may take in `states`:
/// each local event, and each message in `net` addressed to it.
#[expect(
    clippy::mutable_key_type,
    reason = "a ValueKey hashes by a fingerprint fixed when it is built"
)]
pub fn pairs(states: &[Arc<[Value]>], count: usize) -> Vec<(Value, Value)> {
    let oracle = synod_oracle();
    let local = oracle.apply("LocalEvent", &[]).unwrap().elements().unwrap();
    let mut seen: HashSet<ValueKey> = HashSet::new();
    let mut pairs = Vec::new();
    for state in states {
        for p in 0..3 {
            let node = state[0].apply(&Value::Int(p)).unwrap();
            let net = state[1].elements().unwrap();
            let to_p = |m: &&Value| same(&m.apply(&Value::str("to")).unwrap(), &Value::Int(p));
            for event in local.iter().chain(net.iter().filter(to_p)) {
                let pair = Value::tuple(vec![node.clone(), event.clone()]);
                if pairs.len() < count && seen.insert(ValueKey::new(pair).unwrap()) {
                    pairs.push((node.clone(), event.clone()));
                }
            }
        }
    }
    pairs
}
