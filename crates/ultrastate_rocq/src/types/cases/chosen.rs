// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;
use std::sync::Arc;

use ultrastate_tla::{Sampler, TlaType, Value};

use super::case_error::{CaseError, defined};
use super::changed::Changer;
use super::draw;
use super::shown::Shown;
use super::steps::Steps;
use super::subject::{State, Subject, Truths};
use super::table::Table;
use crate::{CaseLimits, RocqError};

/// The changed states drawn for each one wanted, and the most drawn for each one wanted where a
/// property is not yet both true and false.
const DRAWN: usize = 3;
const MOST_DRAWN: usize = 20;

/// A state to compare in, with what `tla-rs` finds there.
pub(super) struct Chosen {
    pub(super) state: State,
    pub(super) truths: Truths,
    pub(super) successors: Vec<State>,
    /// The tags of the events that lead to a successor.
    pub(super) enabled: BTreeSet<usize>,
    /// The tags of the events that a node may take and that lead to none.
    pub(super) disabled: BTreeSet<usize>,
}

/// The states chosen, and how many changed ones were dropped because `tla-rs` finds no value.
pub(super) struct States {
    pub(super) chosen: Vec<Chosen>,
    pub(super) undefined: u64,
}

impl States {
    /// `reachable` and changed copies of them, no more than `limits` allows: the copies spread
    /// over the combinations of truth values that the properties and their conjuncts take.
    pub(super) fn choose(
        subject: &Subject<'_>,
        steps: &mut Steps,
        reachable: Vec<State>,
        limits: &CaseLimits,
        rng: &mut Sampler,
    ) -> Result<Self, RocqError> {
        let wanted = limits.states().saturating_sub(reachable.len());
        let mut states = Self {
            chosen: Vec::new(),
            undefined: 0,
        };
        let mut shown = Shown::default();
        for state in &reachable {
            let truths = subject.truths(state)?;
            shown.add(&truths);
            states
                .chosen
                .push(evaluated(subject, steps, state, truths)?);
        }
        let changed = states.drawn(subject, reachable, wanted, &shown, rng)?;
        let changed = draw::spread(changed, |(_, truths)| truths.clone(), wanted, rng);
        for (state, truths) in changed {
            match defined(evaluated(subject, steps, &state, truths))? {
                Some(chosen) => states.chosen.push(chosen),
                None => states.undefined += 1,
            }
        }
        Ok(states)
    }

    /// Copies of `from` and of other copies, each with one change more, with their truths.
    fn drawn(
        &mut self,
        subject: &Subject<'_>,
        from: Vec<State>,
        wanted: usize,
        shown: &Shown,
        rng: &mut Sampler,
    ) -> Result<Vec<(State, Truths)>, RocqError> {
        let mut seen = Table::default();
        for state in &from {
            let _place = seen.place(&Value::Tuple(Arc::clone(state)))?;
        }
        let reachable = from.len();
        let mut bases = from;
        let mut found = Vec::new();
        let (mut shown, mut draws) = (shown.clone(), 0);
        while draws < wanted * DRAWN || (draws < wanted * MOST_DRAWN && !shown.is_complete()) {
            draws += 1;
            let is_twice = bases.len() > reachable && rng.below(2) == 0;
            let place = if is_twice {
                reachable + draw::place(rng, bases.len() - reachable)
            } else {
                draw::place(rng, reachable)
            };
            let Some(base) = bases.get(place) else {
                break;
            };
            let Some(state) = changed(subject, base, rng)? else {
                continue;
            };
            if !seen.place(&Value::Tuple(Arc::clone(&state)))?.1 {
                continue;
            }
            let Some(truths) = defined(subject.truths(&state))? else {
                self.undefined += 1;
                continue;
            };
            shown.add(&truths);
            bases.push(Arc::clone(&state));
            found.push((state, truths));
        }
        Ok(found)
    }
}

/// `state` with one of its variables changed in one part.
fn changed(
    subject: &Subject<'_>,
    state: &State,
    rng: &mut Sampler,
) -> Result<Option<State>, RocqError> {
    let variables: &[TlaType] = &subject.types.variables;
    let place = draw::place(rng, variables.len());
    let (Some(ty), Some(value)) = (variables.get(place), state.get(place)) else {
        return Ok(None);
    };
    let types = &subject.types;
    let Some(new) = Changer { types, rng }.changed(ty, value)? else {
        return Ok(None);
    };
    let mut values = state.to_vec();
    if let Some(held) = values.get_mut(place) {
        *held = new;
    }
    Ok(Some(values.into()))
}

fn evaluated(
    subject: &Subject<'_>,
    steps: &mut Steps,
    state: &State,
    truths: Truths,
) -> Result<Chosen, CaseError> {
    let taken = subject.events(state, steps)?;
    let tags = |is_enabled: bool| {
        let each = taken.iter().filter(|event| event.is_enabled == is_enabled);
        each.map(|event| event.tag).collect()
    };
    Ok(Chosen {
        enabled: tags(true),
        disabled: tags(false),
        successors: subject.successors(state)?,
        state: Arc::clone(state),
        truths,
    })
}
