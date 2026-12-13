// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Whether a given path ends as a fair behavior does.

use super::graph::classify;
use super::mask::{and_into, both_but, is_empty, or_into, set};
use crate::{Fairness, Model, Path, Strength};

/// Whether a behavior may stutter at `state` for ever under `fairness`:
/// some class is declared, and `state` enables none.
pub(crate) fn stutters<M: Model>(model: &M, fairness: &[Fairness<M>], state: &M::State) -> bool {
    let words = fairness.len().div_ceil(64);
    !fairness.is_empty() && is_empty(&enabled(model, fairness, state, words))
}

/// Whether `path` ends fairly under `fairness`: in a state where it may
/// stutter for ever ([`stutters`]), or by returning to an earlier state
/// equal to its last, from which the states and steps to the end take each
/// class they enable everywhere (a weak class) or anywhere (a strong
/// class).
pub(crate) fn ends_fairly<M>(
    model: &M,
    fairness: &[Fairness<M>],
    path: &Path<M::State, M::Action>,
) -> bool
where
    M: Model,
    M::State: PartialEq,
{
    if stutters(model, fairness, path.last_state()) {
        return true;
    }
    let words = fairness.len().div_ceil(64);
    let mut weak = vec![0; words];
    let mut strong = vec![0; words];
    for (bit, class) in fairness.iter().enumerate() {
        match class.strength() {
            Strength::Weak => set(&mut weak, bit),
            Strength::Strong => set(&mut strong, bit),
        }
    }
    let steps = path.steps();
    (0..steps.len())
        .filter(|&start| steps[start].0 == *path.last_state())
        .any(|start| {
            let mut taken = vec![0; words];
            let mut everywhere = vec![u64::MAX; words];
            let mut somewhere = vec![0; words];
            let mut classes = vec![0; words];
            for (state, action) in &steps[start..] {
                classify(model, fairness, action, &mut classes);
                or_into(&mut taken, &classes);
                let here = enabled(model, fairness, state, words);
                and_into(&mut everywhere, &here);
                or_into(&mut somewhere, &here);
            }
            is_empty(&both_but(&weak, &everywhere, &taken))
                && is_empty(&both_but(&strong, &somewhere, &taken))
        })
}

/// The classes of `fairness` that `state` enables: those of each action
/// with a next state.
fn enabled<M: Model>(
    model: &M,
    fairness: &[Fairness<M>],
    state: &M::State,
    words: usize,
) -> Vec<u64> {
    let mut actions = Vec::new();
    model.actions(state, &mut actions);
    let mut enabled = vec![0; words];
    let mut classes = vec![0; words];
    for action in actions {
        classify(model, fairness, &action, &mut classes);
        if model.next_state(state, action).is_some() {
            or_into(&mut enabled, &classes);
        }
    }
    enabled
}
