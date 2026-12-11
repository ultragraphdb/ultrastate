// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Plans that sort and rename identifiers.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use ultrastate_sweep::{DenseNatMap, Id, Rewrite, RewritePlan};

#[test]
fn from_sort_sorts() {
    let original = vec!['B', 'D', 'C', 'A'];
    let plan = RewritePlan::<Id, _>::from_values_to_sort(&original);
    assert_eq!(plan.reindex(&original), vec!['A', 'B', 'C', 'D']);
    assert_eq!(plan.reindex(&vec![1, 3, 2, 0]), vec![0, 1, 2, 3]);
}

#[test]
fn can_reindex() {
    let swap_first_and_last = RewritePlan::<Id, _>::from_values_to_sort(&vec![2, 1, 0]);
    let rotate_left = RewritePlan::<Id, _>::from_values_to_sort(&vec![2, 0, 1]);

    let original = vec!['A', 'B', 'C'];
    assert_eq!(swap_first_and_last.reindex(&original), vec!['C', 'B', 'A']);
    assert_eq!(rotate_left.reindex(&original), vec!['B', 'C', 'A']);

    let original_deque: VecDeque<_> = vec!['A', 'B', 'C'].into_iter().collect();
    assert_eq!(
        swap_first_and_last.reindex(&original_deque),
        vec!['C', 'B', 'A'].into_iter().collect::<VecDeque<_>>()
    );
    assert_eq!(
        rotate_left.reindex(&original_deque),
        vec!['B', 'C', 'A'].into_iter().collect::<VecDeque<_>>()
    );
}

#[test]
fn can_rewrite() {
    #[derive(Debug, PartialEq)]
    struct GlobalState {
        process_states: DenseNatMap<Id, char>,
        run_sequence: Vec<Id>,
        zombies1: BTreeSet<Id>,
        zombies2: BTreeMap<Id, bool>,
        zombies3: DenseNatMap<Id, bool>,
    }
    impl Rewrite<Id> for GlobalState {
        fn rewrite<S>(&self, plan: &RewritePlan<Id, S>) -> Self {
            Self {
                process_states: self.process_states.rewrite(plan),
                run_sequence: self.run_sequence.rewrite(plan),
                zombies1: self.zombies1.rewrite(plan),
                zombies2: self.zombies2.rewrite(plan),
                zombies3: self.zombies3.rewrite(plan),
            }
        }
    }

    let gs = GlobalState {
        process_states: DenseNatMap::from_iter(['B', 'A', 'A', 'C']),
        run_sequence: Id::vec_from([2, 2, 2, 2, 3]).into_iter().collect(),
        zombies1: Id::vec_from([0, 2]).into_iter().collect(),
        zombies2: vec![(0.into(), true), (2.into(), true)]
            .into_iter()
            .collect(),
        zombies3: vec![true, false, true, false].into_iter().collect(),
    };
    let plan = (&gs.process_states).into();
    assert_eq!(
        gs.rewrite(&plan),
        GlobalState {
            process_states: DenseNatMap::from_iter(['A', 'A', 'B', 'C']),
            run_sequence: Id::vec_from([1, 1, 1, 1, 3]).into_iter().collect(),
            zombies1: Id::vec_from([1, 2]).into_iter().collect(),
            zombies2: vec![(1.into(), true), (2.into(), true)]
                .into_iter()
                .collect(),
            zombies3: vec![false, true, true, false].into_iter().collect(),
        }
    );
}
