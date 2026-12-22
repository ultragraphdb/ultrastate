// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use ultrastate_tla::Value;

use super::case_error::CaseError;
use super::changed::apply_error;
use super::subject::Subject;
use super::table::Table;
use super::types_of::same;
use crate::RocqError;

/// What `Step` gives on a node and an event.
#[derive(Clone, Debug)]
pub(super) struct Outcome {
    /// The place of the next node among the nodes.
    pub(super) node: usize,
    /// The messages it sends.
    pub(super) sent: Vec<Value>,
    pub(super) is_changed: bool,
    /// Which fields of the node change, by their places, and how many messages go out.
    pub(super) effect: (Vec<usize>, usize),
}

impl Outcome {
    /// Whether the step changes the node or sends a message.
    pub(super) fn is_taken(&self) -> bool {
        self.is_changed || !self.sent.is_empty()
    }
}

/// `Step` on every pair asked for, each evaluated once, with the nodes and the events met.
#[derive(Default)]
pub(super) struct Steps {
    pub(super) nodes: Table,
    pub(super) events: Table,
    tags: Vec<usize>,
    done: HashMap<(usize, usize), Outcome>,
    /// The pairs in the order they were first asked for.
    order: Vec<(usize, usize)>,
}

impl Steps {
    /// `Step(node, event)` with the place of the event's tag among those of the events.
    pub(super) fn step(
        &mut self,
        subject: &Subject<'_>,
        node: &Value,
        event: &Value,
    ) -> Result<(usize, Outcome), CaseError> {
        let (n, _) = self.nodes.place(node)?;
        let (e, is_new) = self.events.place(event)?;
        if is_new {
            let tag = apply_error(event.apply(&Value::str("tag")))?;
            let all = &subject.types.events;
            let place = all
                .iter()
                .position(|known| same(&Value::str(&known.tag), &tag));
            let place = place.ok_or_else(|| {
                RocqError::new(&format!("an event of the unknown tag {tag}"), None)
            })?;
            self.tags.push(place);
        }
        let tag = self.tags.get(e).copied().unwrap_or_default();
        if let Some(known) = self.done.get(&(n, e)) {
            return Ok((tag, known.clone()));
        }
        let outcome = self.evaluated(subject, node, event)?;
        let _none = self.done.insert((n, e), outcome.clone());
        self.order.push((n, e));
        Ok((tag, outcome))
    }

    fn evaluated(
        &mut self,
        subject: &Subject<'_>,
        node: &Value,
        event: &Value,
    ) -> Result<Outcome, CaseError> {
        let result = subject.oracle.step(node, event)?;
        let next = apply_error(result.apply(&Value::str("node")))?;
        let Value::Tuple(sent) = apply_error(result.apply(&Value::str("out")))? else {
            let what = "a Step whose out is no sequence";
            return Err(RocqError::new(what, None).into());
        };
        let mut changed = Vec::new();
        for (place, field) in subject.types.fields.iter().enumerate() {
            let key = Value::str(field.name());
            if !same(
                &apply_error(node.apply(&key))?,
                &apply_error(next.apply(&key))?,
            ) {
                changed.push(place);
            }
        }
        Ok(Outcome {
            node: self.nodes.place(&next)?.0,
            is_changed: !changed.is_empty(),
            effect: (changed, sent.len()),
            sent: sent.to_vec(),
        })
    }

    /// The pairs asked for, in order, each with its event's tag and what it gives.
    pub(super) fn pairs(&self) -> impl Iterator<Item = ((usize, usize), usize, &Outcome)> {
        self.order.iter().filter_map(|pair| {
            let tag = self.tags.get(pair.1)?;
            Some((*pair, *tag, self.done.get(pair)?))
        })
    }

    /// The place among the events' tags of the tag of the event at `event`.
    pub(super) fn tag(&self, event: usize) -> Result<usize, RocqError> {
        let found = self.tags.get(event).copied();
        found.ok_or_else(|| RocqError::new(&format!("no event at {event}"), None))
    }

    /// What the pair `pair` of places gave.
    pub(super) fn outcome(&self, pair: (usize, usize)) -> Result<&Outcome, RocqError> {
        let found = self.done.get(&pair);
        found.ok_or_else(|| RocqError::new(&format!("no step of the pair {pair:?}"), None))
    }
}
