// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;
use std::sync::Arc;

use tla_tools_resolve::DefId;
use ultrastate_tla::{ClusterShape, Oracle, OracleError, StatePredicate, TlaModel, Value};

use super::case_error::CaseError;
use super::changed::{apply_error, elements};
use super::steps::{Outcome, Steps};
use super::types_of::TypesOf;
use crate::RocqError;

/// A state: one value for each variable, in declaration order.
pub(super) type State = Arc<[Value]>;

/// The specification at one configuration, as `tla-rs` evaluates it.
pub(super) struct Subject<'m> {
    pub(super) oracle: Oracle,
    pub(super) types: TypesOf<'m>,
    /// The places of the nodes and of the network among the variables.
    pub(super) nodes: usize,
    pub(super) net: usize,
    address: Value,
    pub(super) node_ids: Vec<Value>,
    pub(super) local_events: Vec<Value>,
    pub(super) properties: Vec<StatePredicate>,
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
    pub(super) id: Value,
    pub(super) outcome: Outcome,
    /// Whether it changes the node or sends a message that the network lacks.
    pub(super) is_enabled: bool,
}

impl<'m> Subject<'m> {
    /// The subject of `model` with the properties `properties`.
    pub(super) fn read(model: &'m TlaModel, properties: &[String]) -> Result<Self, RocqError> {
        let shape = ClusterShape::read(model.module())?;
        let set = |def: DefId| {
            let value = model.eval_definition(def);
            elements(&value.map_err(|what| RocqError::new(&what, None))?)
        };
        let properties = properties
            .iter()
            .map(|name| StatePredicate::new(model, name));
        Ok(Self {
            oracle: Oracle::new(model)?,
            types: TypesOf::read(model)?,
            nodes: shape.nodes().index(),
            net: shape.net().index(),
            address: Value::str(shape.address()),
            node_ids: set(shape.node_ids())?,
            local_events: set(shape.local_events())?,
            properties: properties.collect::<Result<_, OracleError>>()?,
        })
    }

    /// The value of the variable at the place `variable` in `state`.
    pub(super) fn held<'s>(&self, state: &'s State, variable: usize) -> Result<&'s Value, RocqError> {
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
            truths.conjuncts.push(parts.collect::<Result<_, OracleError>>()?);
        }
        Ok(truths)
    }

    /// Every event that a node may take in `state`, with what it does: each local event, and the
    /// arrival of each message addressed to the node.
    pub(super) fn events(&self, state: &State, steps: &mut Steps) -> Result<Vec<Taken>, CaseError> {
        let net = self.held(state, self.net)?;
        let messages = elements(net)?;
        let mut taken = Vec::new();
        for id in &self.node_ids {
            let node = apply_error(self.held(state, self.nodes)?.apply(id))?;
            let mut arriving = Vec::new();
            for message in &messages {
                if super::types_of::same(&apply_error(message.apply(&self.address))?, id) {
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
                    id: id.clone(),
                    outcome,
                    is_enabled,
                });
            }
        }
        Ok(taken)
    }

    /// The places among the events' tags of those that are enabled among `taken`, with the number
    /// of times each is.
    pub(super) fn enabled(taken: &[Taken]) -> BTreeMap<usize, usize> {
        let mut enabled = BTreeMap::new();
        for event in taken.iter().filter(|event| event.is_enabled) {
            *enabled.entry(event.tag).or_default() += 1;
        }
        enabled
    }
}

/// `states`, each once, in the order given.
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
