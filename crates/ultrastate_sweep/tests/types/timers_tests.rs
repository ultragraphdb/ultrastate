// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! An actor's timers and random choices.

use ultrastate_sweep::{Id, RandomChoices, Rewrite, RewritePlan, Timers};

#[test]
fn timers_are_set_and_cancelled() {
    let mut timers = Timers::default();
    assert!(timers.set('a'));
    assert!(!timers.set('a'));
    assert!(timers.set('b'));
    assert_eq!(timers.iter().count(), 2);
    assert!(timers.cancel(&'a'));
    assert!(!timers.cancel(&'a'));
    timers.cancel_all();
    assert_eq!(timers.iter().count(), 0);
    let plan = RewritePlan::<Id, _>::from_values_to_sort(&[1, 0]);
    assert_eq!(timers.rewrite(&plan), timers);
}

#[test]
fn random_choices_are_offered_and_withdrawn() {
    let mut choices = RandomChoices::default();
    choices.insert("k".to_owned(), vec![Id::from(0_usize)]);
    assert_eq!(choices.map().len(), 1);
    let plan = RewritePlan::<Id, _>::from_values_to_sort(&[1, 0]);
    let rewritten = choices.rewrite(&plan);
    assert_eq!(rewritten.map()["k"], vec![Id::from(1_usize)]);
    assert_eq!(choices.remove("k"), Some(vec![Id::from(0_usize)]));
    assert_eq!(choices.remove("k"), None);
    choices.insert("k".to_owned(), vec![]);
    choices.clear();
    assert!(choices.map().is_empty());
}
