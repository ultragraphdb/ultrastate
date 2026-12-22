// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{Sampler, Value};

use super::case_error::defined;
use super::draw;
use super::steps::Steps;
use super::subject::Subject;
use super::types_of::drawn;
use crate::{CaseLimits, RocqError};

/// A pair met before, with its event's tag, whether the step is taken and what it changes.
type Met = ((usize, usize), usize, (bool, (Vec<usize>, usize)));

/// The draws of a random pair for each one wanted.
const DRAWS: usize = 4;

/// The pairs of a node and an event on which `Step` is compared, by their places among the nodes
/// and the events of the steps, and how many there are in all.
pub(super) struct Pairs {
    pub(super) chosen: Vec<(usize, usize)>,
    /// The pairs of a node of `Node` and an event of `Event`; `None` past 2^128.
    pub(super) total: Option<u128>,
    pub(super) undefined: u64,
}

impl Pairs {
    /// Every pair if they are no more than `limits` allows, and otherwise as many for each tag of
    /// the events: first pairs the chosen states met, spread over what the step does, then pairs
    /// of a node met or drawn and an event drawn.
    pub(super) fn choose(
        subject: &Subject<'_>,
        steps: &mut Steps,
        limits: &CaseLimits,
        rng: &mut Sampler,
    ) -> Result<Self, RocqError> {
        let events: Option<u128> = subject
            .types
            .events
            .iter()
            .try_fold(0_u128, |sum, tagged| sum.checked_add(tagged.domain.size()));
        let total = subject
            .types
            .node
            .cardinality()
            .zip(events)
            .and_then(|(nodes, events)| nodes.checked_mul(events));
        let mut pairs = Self {
            chosen: Vec::new(),
            total,
            undefined: 0,
        };
        if total.is_some_and(|total| total <= limits.pairs() as u128) {
            pairs.all(subject, steps)?;
        } else {
            pairs.drawn(subject, steps, limits.pairs(), rng)?;
        }
        pairs.chosen.sort_unstable();
        pairs.chosen.dedup();
        Ok(pairs)
    }

    fn all(&mut self, subject: &Subject<'_>, steps: &mut Steps) -> Result<(), RocqError> {
        let nodes = subject.types.all(&subject.types.node)?;
        let events: Vec<Value> = subject
            .types
            .events
            .iter()
            .flat_map(|tagged| (0..tagged.domain.size()).filter_map(|at| tagged.domain.get(at)))
            .collect();
        for node in &nodes {
            for event in &events {
                self.add(subject, steps, node, event)?;
            }
        }
        Ok(())
    }

    fn drawn(
        &mut self,
        subject: &Subject<'_>,
        steps: &mut Steps,
        wanted: usize,
        rng: &mut Sampler,
    ) -> Result<(), RocqError> {
        let tags = &subject.types.events;
        let each = wanted / tags.len().max(1);
        let met: Vec<Met> = steps
            .pairs()
            .map(|(pair, tag, outcome)| (pair, tag, (outcome.is_taken(), outcome.effect.clone())))
            .collect();
        for (place, tagged) in tags.iter().enumerate() {
            let known = met.iter().filter(|(_, tag, _)| *tag == place).cloned();
            let known = draw::spread(
                known.collect(),
                |(_, _, effect)| effect.clone(),
                each / 2,
                rng,
            );
            let start = self.chosen.len();
            self.chosen
                .extend(known.into_iter().map(|(pair, _, _)| pair));
            let mut draws = 0;
            while self.chosen.len() - start < each && draws < each * DRAWS {
                draws += 1;
                let node = if steps.nodes.len() == 0 || rng.below(4) == 0 {
                    subject.types.any(&subject.types.node, rng)?
                } else {
                    Some(
                        steps
                            .nodes
                            .value(draw::place(rng, steps.nodes.len()))?
                            .clone(),
                    )
                };
                let (Some(node), Some(event)) = (node, drawn(&tagged.domain, rng)) else {
                    continue;
                };
                self.add(subject, steps, &node, &event)?;
            }
        }
        Ok(())
    }

    /// Adds the pair of `node` and `event`, unless `tla-rs` finds no value for it.
    fn add(
        &mut self,
        subject: &Subject<'_>,
        steps: &mut Steps,
        node: &Value,
        event: &Value,
    ) -> Result<(), RocqError> {
        if defined(steps.step(subject, node, event))?.is_none() {
            self.undefined += 1;
            return Ok(());
        }
        let n = steps.nodes.place(node)?.0;
        let e = steps.events.place(event)?.0;
        self.chosen.push((n, e));
        Ok(())
    }
}
