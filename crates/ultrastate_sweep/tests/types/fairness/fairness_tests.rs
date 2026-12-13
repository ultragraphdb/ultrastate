// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A fairness class's parts, and the default of none.

use crate::utils_tests::grid::{Grid, Move};
use crate::utils_tests::livelock::{Act, Livelock};
use ultrastate_sweep::{ActionClass, Fairness, Model, Strength};

/// The class of the move of index `index` in `[Up, Right]`.
const NTH_MOVE: ActionClass<Grid> =
    |_, index, action| [Move::Up, Move::Right].get(index) == Some(action);

#[test]
fn holds_its_parts() {
    let class = Fairness::<Grid>::weak("right", 1, NTH_MOVE);
    let copy = class.clone();
    let grid = Grid { side: 2 };
    assert_eq!(copy.strength(), Strength::Weak);
    assert_eq!(copy.name(), "right");
    assert_eq!(copy.index(), 1);
    assert!(copy.includes(&grid, &Move::Right));
    assert!(!copy.includes(&grid, &Move::Up));
    assert!((copy.class())(&grid, 0, &Move::Up));
}

#[test]
fn strong_and_new_set_the_strength() {
    assert_eq!(
        Fairness::<Grid>::strong("up", 0, NTH_MOVE).strength(),
        Strength::Strong
    );
    let class = Fairness::<Grid>::new(Strength::Weak, "up", 0, NTH_MOVE);
    assert_eq!(class.strength(), Strength::Weak);
    assert!(class.includes(&Grid { side: 1 }, &Move::Up));
}

#[test]
fn a_model_declares_no_fairness_by_default() {
    assert!(Grid { side: 1 }.fairness().is_empty());
}

#[test]
fn a_model_declares_its_classes() {
    let model = Livelock {
        finish: Some(Strength::Strong),
        wait: false,
    };
    let classes = model.fairness();
    assert_eq!(classes.len(), 1);
    assert_eq!(classes[0].name(), "finish");
    assert!(classes[0].includes(&model, &Act::Finish));
    assert!(!classes[0].includes(&model, &Act::Spin));
}
