// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 00:24:28 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 2b463f7bf8b0aa582b07b7251c1db4a7e3bc8ebf641af8b014a1a2b4a50340b9

//! The type `PairWorker`.

use std::collections::HashMap;
use std::sync::Arc;

use paxos_multi::{step, Event, Node, NodeOut};
use ultrastate_tla::{AdmittedPair, NodeSteps, Oracle, Value};

use super::decode;
use crate::{Alpha, Decode};

/// The events a worker keeps, past which it forgets them all.
const EVENTS: usize = 1 << 16;

/// What one thread works out once for the pairs that share a node or an event: both decoded,
/// each given back by α, and α of each result of the node.
///
/// A node or event is known again by its record in memory, which the worker holds, so that no
/// other takes its place.
pub(super) struct PairWorker<'o> {
    oracle: &'o Oracle,
    node: Option<KnownNode<'o>>,
    events: HashMap<usize, (Value, Event)>,
}

/// A node, decoded, with `Step` on it and α of each result of the generated `step` on it.
struct KnownNode<'o> {
    value: Value,
    node: Node,
    steps: NodeSteps<'o>,
    results: HashMap<NodeOut, Value>,
}

impl<'o> PairWorker<'o> {
    /// A worker that knows no pair.
    pub(super) fn new(oracle: &'o Oracle) -> Self {
        Self {
            oracle,
            node: None,
            events: HashMap::new(),
        }
    }

    /// Whether the node and the event of `pair` decode, α gives both back, and the generated
    /// `step` gives a value whose α is what `Step` gives, and which α's inverse gives back from
    /// it: then `Step`'s result decodes to what `step` gives. `false` when any part fails, or
    /// does not evaluate.
    pub(super) fn agrees(&mut self, pair: &AdmittedPair<'_>) -> bool {
        self.agreement(pair).unwrap_or(false)
    }

    /// [`PairWorker::agrees`]; `None` when a part does not decode or evaluate.
    fn agreement(&mut self, pair: &AdmittedPair<'_>) -> Option<bool> {
        let event = self.event(pair.event())?;
        let oracle = self.oracle;
        let known = self.node(pair.node())?;
        let spec = known.steps.step(pair.event()).ok()?;
        let given = step(known.node, event);
        if let Some(alpha) = known.results.get(&given) {
            return Some(oracle.equal(alpha, &spec));
        }
        let alpha = given.alpha(oracle).ok()?;
        if NodeOut::decode(&alpha).ok()? != given {
            return None;
        }
        let equal = oracle.equal(&alpha, &spec);
        let _: Option<Value> = known.results.insert(given, alpha);
        Some(equal)
    }

    /// The node `value`, decoded unless it is the node known.
    fn node(&mut self, value: &Value) -> Option<&mut KnownNode<'o>> {
        let known = (self.node.as_ref())
            .is_some_and(|known| address(value).is_some_and(|a| address(&known.value) == Some(a)));
        if !known {
            self.node = Some(KnownNode {
                value: value.clone(),
                node: decode(self.oracle, value).ok()?,
                steps: self.oracle.steps_of(value).ok()?,
                results: HashMap::new(),
            });
        }
        self.node.as_mut()
    }

    /// The event `value`, decoded unless it is known.
    fn event(&mut self, value: &Value) -> Option<Event> {
        let at = address(value);
        if let Some((_, event)) = at.and_then(|at| self.events.get(&at)) {
            return Some(*event);
        }
        let event = decode(self.oracle, value).ok()?;
        if let Some(at) = at {
            if self.events.len() >= EVENTS {
                self.events.clear();
            }
            let _: Option<(Value, Event)> = self.events.insert(at, (value.clone(), event));
        }
        Some(event)
    }
}

/// Where the record `value` lies in memory; `None` for another value.
fn address(value: &Value) -> Option<usize> {
    if let Value::Func(record) = value {
        Some(Arc::as_ptr(record).addr())
    } else {
        None
    }
}
