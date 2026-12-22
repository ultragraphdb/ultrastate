// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;

use tla_tools_resolve::DefId;
use ultrastate_tla::{
    ClusterShape, MachineShape, Oracle, OracleError, StatePredicate, TlaModel, Value,
};

use super::case_error::CaseError;
use super::changed::{apply_error, elements, with};
use super::steps::{Outcome, Steps};
use super::types_of::{TypesOf, same};
use crate::RocqError;

/// A state: one value for each variable, in declaration order.
pub(super) type State = Arc<[Value]>;

/// The specification at one configuration, as `tla-rs` evaluates it.
pub(super) struct Subject<'m> {
    pub(super) oracle: Oracle,
    pub(super) types: TypesOf<'m>,
    /// The place among the variables of the nodes, or of the state of a single machine.
    nodes: usize,
    cluster: Option<Cluster>,
    /// The local events, or all events of a single machine.
    local_events: Vec<Value>,
    pub(super) properties: Vec<StatePredicate>,
}

/// What only a cluster has: the place of the network among the variables, the field of a message
/// that names its addressee, and the identities of the nodes.
struct Cluster {
    net: usize,
    address: Value,
    node_ids: Vec<Value>,
}

/// What a state shows: the truth of each property, and of each conjunct of each property.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Truths {
    pub(super) properties: Vec<bool>,
    pub(super) conjuncts: Vec<Vec<bool>>,
}

/// An event of a node in a state with what it does.
pub(super) struct Taken {
    /// The place of the event's tag among those of the events.
    pub(super) tag: usize,
    /// The node's identity; none in a single machine.
    id: Option<Value>,
    outcome: Outcome,
    /// Whether it changes the node or sends a message, one that the network lacks in a cluster.
    pub(super) is_enabled: bool,
}

impl<'m> Subject<'m> {
    /// The subject of `model` with the properties `properties`.
    pub(super) fn read(model: &'m TlaModel, properties: &[String]) -> Result<Self, RocqError> {
        let set = |def: DefId| {
            let value = model.eval_definition(def);
            elements(&value.map_err(|what| RocqError::new(&what, None))?)
        };
        let module = model.module();
        let (nodes, cluster, events, oracle) = if MachineShape::is_in(module) {
            let shape = MachineShape::read(module)?;
            let oracle = Oracle::of_machine(model)?;
            (shape.node(), None, shape.events(), oracle)
        } else {
            let shape = ClusterShape::read(module)?;
            let cluster = Cluster {
                net: shape.net().index(),
                address: Value::str(shape.address()),
                node_ids: set(shape.node_ids())?,
            };
            let oracle = Oracle::new(model)?;
            (shape.nodes(), Some(cluster), shape.local_events(), oracle)
        };
        let properties = properties
            .iter()
            .map(|name| StatePredicate::new(model, name));
        Ok(Self {
            oracle,
            types: TypesOf::read(model)?,
            nodes: nodes.index(),
            cluster,
            local_events: set(events)?,
            properties: properties.collect::<Result<_, OracleError>>()?,
        })
    }

    /// The initial node of each identity; of a single machine its initial state, with 0.
    pub(super) fn init_nodes(&self) -> Result<Vec<(Value, Value)>, RocqError> {
        let one = [Value::Int(0)];
        let ids = self.cluster.as_ref().map_or(&one[..], |of| &of.node_ids);
        let nodes = ids
            .iter()
            .map(|id| Ok((id.clone(), self.oracle.init_node(id)?)));
        nodes.collect()
    }

    /// The value of the variable at the place `variable` in `state`.
    fn held<'s>(&self, state: &'s State, variable: usize) -> Result<&'s Value, RocqError> {
        let value = state.get(variable);
        value.ok_or_else(|| RocqError::new("a state without one of its variables", None))
    }

    /// The initial states, each once.
    pub(super) fn initial(&self) -> Result<Vec<State>, RocqError> {
        distinct(self.oracle.init_states()?)
    }

    /// The successors of `state`, each once.
    pub(super) fn successors(&self, state: &State) -> Result<Vec<State>, CaseError> {
        Ok(distinct(self.oracle.successors(state)?)?)
    }

    /// The truth of the properties and of their conjuncts in `state`.
    pub(super) fn truths(&self, state: &State) -> Result<Truths, CaseError> {
        let mut truths = Truths::default();
        for property in &self.properties {
            truths.properties.push(property.holds(state)?);
            let parts = property.conjuncts().iter().map(|part| part.holds(state));
            truths
                .conjuncts
                .push(parts.collect::<Result<_, OracleError>>()?);
        }
        Ok(truths)
    }

    /// Every event that a node may take in `state`, with what it does: each local event, and the
    /// arrival of each message addressed to the node. A single machine may take every event.
    pub(super) fn events(&self, state: &State, steps: &mut Steps) -> Result<Vec<Taken>, CaseError> {
        let nodes = self.held(state, self.nodes)?;
        let Some(cluster) = &self.cluster else {
            return self
                .local_events
                .iter()
                .map(|event| {
                    let (tag, outcome) = steps.step(self, nodes, event)?;
                    Ok(Taken {
                        tag,
                        id: None,
                        is_enabled: outcome.is_taken(),
                        outcome,
                    })
                })
                .collect();
        };
        let net = self.held(state, cluster.net)?;
        let messages = elements(net)?;
        let mut taken = Vec::new();
        for id in &cluster.node_ids {
            let node = apply_error(nodes.apply(id))?;
            let mut arriving = Vec::new();
            for message in &messages {
                if same(&apply_error(message.apply(&cluster.address))?, id) {
                    arriving.push(message);
                }
            }
            for event in self.local_events.iter().chain(arriving) {
                let (tag, outcome) = steps.step(self, &node, event)?;
                let mut is_enabled = outcome.is_changed;
                for message in &outcome.sent {
                    is_enabled |= !apply_error(net.contains(message))?;
                }
                taken.push(Taken {
                    tag,
                    id: Some(id.clone()),
                    outcome,
                    is_enabled,
                });
            }
        }
        Ok(taken)
    }

    /// The nodes and the network of `state`, or the state of a single machine: what an event
    /// alone decides of the next state.
    pub(super) fn moved(&self, state: &State) -> Result<Value, RocqError> {
        let nodes = self.held(state, self.nodes)?.clone();
        let Some(cluster) = &self.cluster else {
            return Ok(nodes);
        };
        let net = self.held(state, cluster.net)?.clone();
        Ok(Value::tuple(vec![nodes, net]))
    }

    /// What [`Subject::moved`] gives of the state after `event` in `state`.
    pub(super) fn moved_by(
        &self,
        state: &State,
        event: &Taken,
        steps: &Steps,
    ) -> Result<Value, RocqError> {
        let node = steps.nodes.value(event.outcome.node)?;
        let (Some(cluster), Some(id)) = (&self.cluster, &event.id) else {
            return Ok(node.clone());
        };
        let net = self.held(state, cluster.net)?;
        let sent = apply_error(Value::set(event.outcome.sent.clone()))?;
        Ok(Value::tuple(vec![
            with(self.held(state, self.nodes)?, id, node)?,
            apply_error(net.cup(&sent))?,
        ]))
    }
}

fn distinct(states: Vec<State>) -> Result<Vec<State>, RocqError> {
    let mut table = super::table::Table::default();
    let mut once = Vec::new();
    for state in states {
        if table.place(&Value::Tuple(Arc::clone(&state)))?.1 {
            once.push(state);
        }
    }
    Ok(once)
}
