// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A model that solves a linear Diophantine equation in `u8`.

use std::num::Wrapping;
use ultrastate_sweep::{Model, Property};

/// Finds `x` and `y` such that `a*x + b*y = c`, all values in `u8` with
/// wrapping arithmetic. Its state space is every pair of `u8`s: 65,536
/// states, each offering two actions.
pub struct LinearEquation {
    pub a: u8,
    pub b: u8,
    pub c: u8,
}

/// A step of the search.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Guess {
    IncreaseX,
    IncreaseY,
}

impl Model for LinearEquation {
    type State = (u8, u8);
    type Action = Guess;

    fn init_states(&self) -> Vec<Self::State> {
        vec![(0, 0)]
    }

    fn actions(&self, _state: &Self::State, actions: &mut Vec<Self::Action>) {
        actions.push(Guess::IncreaseX);
        actions.push(Guess::IncreaseY);
    }

    fn next_state(&self, state: &Self::State, action: Self::Action) -> Option<Self::State> {
        let (x, y) = *state;
        match action {
            Guess::IncreaseX => Some((x.wrapping_add(1), y)),
            Guess::IncreaseY => Some((x, y.wrapping_add(1))),
        }
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::sometimes(
            "solvable",
            |equation: &LinearEquation, solution: &(u8, u8)| {
                let (x, y) = (Wrapping(solution.0), Wrapping(solution.1));
                let (a, b, c) = (
                    Wrapping(equation.a),
                    Wrapping(equation.b),
                    Wrapping(equation.c),
                );
                a * x + b * y == c
            },
        )]
    }
}
