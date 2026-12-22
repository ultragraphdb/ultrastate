// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use ultrastate_tla::{Sampler, Value, ValueKey};

use super::changed::{apply_error, with};
use super::draw;
use super::steps::Steps;
use super::subject::{State, Subject, Taken};
use super::table::Table;
use crate::RocqError;

/// At most `wanted` reachable states of `subject`, each new. The search goes on from a state that
/// the rarest kind of event led to, half of the time the one found last, so that it comes to deep
/// states and to every kind of event.
pub(super) fn reachable(
    subject: &Subject<'_>,
    steps: &mut Steps,
    wanted: usize,
    rng: &mut Sampler,
) -> Result<Vec<State>, RocqError> {
    let mut seen = Table::default();
    // The states to go on from, by the tag of the event that led there, and how often each tag was
    // gone on from.
    let mut open: BTreeMap<usize, (usize, Vec<State>)> = BTreeMap::new();
    for state in subject.initial()? {
        let _place = seen.place(&Value::Tuple(Arc::clone(&state)))?;
        open.entry(usize::MAX).or_default().1.push(state);
    }
    let mut found = Vec::new();
    while found.len() < wanted {
        let waiting = open.values_mut().filter(|(_, states)| !states.is_empty());
        let Some((times, states)) = waiting.min_by_key(|(times, _)| *times) else {
            break;
        };
        *times += 1;
        if rng.below(2) == 0 {
            let last = states.len() - 1;
            states.swap(draw::place(rng, last + 1), last);
        }
        let Some(state) = states.pop() else { break };
        let taken = subject.events(&state, steps)?;
        let causes = causes(subject, &state, steps, &taken)?;
        for next in draw::shuffled(subject.successors(&state)?, rng) {
            if seen.place(&Value::Tuple(Arc::clone(&next)))?.1 {
                let tag = causes.get(&print(subject, &next)?);
                let tag = tag.copied().unwrap_or(usize::MAX);
                open.entry(tag).or_default().1.push(next);
            }
        }
        found.push(state);
    }
    Ok(found)
}

/// The tag of an event that leads from `state` to each next pair of nodes and network.
pub(super) fn causes(
    subject: &Subject<'_>,
    state: &State,
    steps: &Steps,
    taken: &[Taken],
) -> Result<HashMap<u64, usize>, RocqError> {
    let (nodes, net) = (
        subject.held(state, subject.nodes)?,
        subject.held(state, subject.net)?,
    );
    let mut causes = HashMap::new();
    for event in taken.iter().filter(|event| event.is_enabled) {
        let node = steps.nodes.value(event.outcome.node)?;
        let sent = apply_error(Value::set(event.outcome.sent.clone()))?;
        let next = Value::tuple(vec![
            with(nodes, &event.id, node)?,
            apply_error(net.cup(&sent))?,
        ]);
        let _former = causes.insert(ValueKey::new(next)?.fingerprint(), event.tag);
    }
    Ok(causes)
}

/// The fingerprint of the nodes and the network of `state`.
pub(super) fn print(subject: &Subject<'_>, state: &State) -> Result<u64, RocqError> {
    let pair = [subject.nodes, subject.net].map(|variable| subject.held(state, variable).cloned());
    let [nodes, net] = pair;
    Ok(ValueKey::new(Value::tuple(vec![nodes?, net?]))?.fingerprint())
}
