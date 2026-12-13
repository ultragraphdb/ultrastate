// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A directed graph on the states 0, 1 and 2, given by bit masks, with one
//! `eventually` property over a target set and fairness over its actions;
//! and the answer to that property, without fairness, computed without a
//! search.

use ultrastate_sweep::{Fairness, Model, Property};

/// The number of states.
pub const STATES: u8 = 3;

/// A graph on [`STATES`] states: bit `3 * from + to` of `edges` is the edge
/// from `from` to `to`; bit `s` of `inits` makes `s` initial, of `targets`
/// makes `s` a target. The action of the edge to `s` is `s`; bit `s` of
/// `strong` makes it strongly fair, else bit `s` of `weak` weakly fair.
#[derive(Clone, Copy, Debug)]
pub struct TinyGraph {
    pub edges: u16,
    pub inits: u8,
    pub targets: u8,
    pub weak: u8,
    pub strong: u8,
}

impl TinyGraph {
    /// The successors of `state`, in ascending order.
    pub fn successors(self, state: u8) -> Vec<u8> {
        (0..STATES)
            .filter(|to| self.edges & (1 << (STATES * state + to)) != 0)
            .collect()
    }

    pub fn is_target(self, state: u8) -> bool {
        self.targets & (1 << state) != 0
    }

    /// Whether every behavior from every initial state reaches a target,
    /// where a behavior ends at a state with no successors and may
    /// otherwise go on forever.
    ///
    /// The least fixed point of `X₀ = targets`,
    /// `Xᵢ₊₁ = Xᵢ ∪ {s | s has successors, all in Xᵢ}` holds the states every
    /// behavior from which reaches a target; it uses neither a search order
    /// nor cycles.
    pub fn eventually_holds(self) -> bool {
        let mut reach = self.targets;
        loop {
            let mut next = reach;
            for state in 0..STATES {
                let successors = self.successors(state);
                if !successors.is_empty() && successors.iter().all(|s| reach & (1 << s) != 0) {
                    next |= 1 << state;
                }
            }
            if next == reach {
                return self.inits & !reach == 0;
            }
            reach = next;
        }
    }
}

impl Model for TinyGraph {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<Self::State> {
        (0..STATES).filter(|s| self.inits & (1 << s) != 0).collect()
    }

    fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>) {
        actions.extend(self.successors(*state));
    }

    fn next_state(&self, _: &Self::State, action: Self::Action) -> Option<Self::State> {
        Some(action)
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        (0..STATES)
            .filter_map(|s| {
                let index = usize::from(s);
                if self.strong & (1 << s) != 0 {
                    Some(Fairness::strong("to", index, |_, index, action| {
                        usize::from(*action) == index
                    }))
                } else if self.weak & (1 << s) != 0 {
                    Some(Fairness::weak("to", index, |_, index, action| {
                        usize::from(*action) == index
                    }))
                } else {
                    None
                }
            })
            .collect()
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("target", |graph, s| {
            graph.is_target(*s)
        })]
    }
}
