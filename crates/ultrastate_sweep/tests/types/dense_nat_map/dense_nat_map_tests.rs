// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A map keyed by the naturals from zero.

use std::collections::{BTreeMap, BTreeSet};
use ultrastate_sweep::{DenseNatMap, Id, Rewrite, RewritePlan};

#[test]
fn can_construct_and_insert() {
    let mut m = DenseNatMap::new();
    let _previous = m.insert(Id::from(0), "first");
    let _second = m.insert(Id::from(1), "second");
    assert_eq!(
        m.into_iter().collect::<BTreeSet<_>>(),
        vec![
            (Id::from(1), "second"), // out of order is fine here
            (Id::from(0), "first"),
        ]
        .into_iter()
        .collect()
    );
}

#[test]
#[should_panic(expected = "Out of bounds. index=1, len=0")]
fn panics_on_out_of_order_insertion() {
    let mut m = DenseNatMap::new();
    let _previous = m.insert(Id::from(1), "second");
}

#[test]
#[rustfmt::skip]
fn can_rewrite() {
    // This test relies on having a second rewritten type besides `Id`, which we call `Id2`.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Id2(usize);
    impl From<usize> for Id2 {
        fn from(input: usize) -> Self { Id2(input) }
    }
    impl From<Id2> for usize {
        fn from(input: Id2) -> Self { input.0 }
    }
    impl Rewrite<Id2> for Id2 {
        fn rewrite<S>(&self, plan: &RewritePlan<Id2, S>) -> Self {
            plan.rewrite(self)
        }
    }
    impl Rewrite<Id2> for Id {
        fn rewrite<S>(&self, _: &RewritePlan<Id2, S>) -> Self { *self }
    }
    impl Rewrite<Id> for Id2 {
        fn rewrite<S>(&self, _: &RewritePlan<Id, S>) -> Self { *self }
    }

    // Now we simulate the fields of a data structure that needs to be rewritten. Most "fields"
    // here leverage `Ids`, but the third field is indexed by `Id2`.
    let f1 = DenseNatMap::<Id, _>::from_iter(['B', 'C', 'A', 'D']);
    let f2 = DenseNatMap::<Id, _>::from_iter(['X', 'Y', 'W', 'Z']);
    let f3 = DenseNatMap::<Id2, _>::from_iter(['X', 'Y', 'W', 'Z']);
    let f4 = BTreeMap::from_iter([('!', Id::from(0))]);
    let f5 = BTreeMap::from_iter([(Id::from(0), '!')]);

    // Rewriting based on `Id` symmetry importantly does *not* reindex the third field.
    let plan = RewritePlan::from(&f1);
    assert_eq!(
        f1.rewrite(&plan),
        DenseNatMap::from_iter(['A', 'B', 'C', 'D']));
    assert_eq!(
        f2.rewrite(&plan),
        DenseNatMap::from_iter(['W', 'X', 'Y', 'Z']));
    assert_eq!(
        f3.rewrite(&plan),
        DenseNatMap::from_iter(['X', 'Y', 'W', 'Z']) // *not* reindexed
    );
    assert_eq!(
        f4.rewrite(&plan),
        BTreeMap::from_iter([('!', Id::from(1))]));
    assert_eq!(
        f5.rewrite(&plan),
        BTreeMap::from_iter([(Id::from(1), '!')]));

    // Rewriting based on `Id2` on the other hand impacts *only* the third field.
    let id2_plan = RewritePlan::from(&f3);
    assert_eq!(
        f1.rewrite(&id2_plan),
        DenseNatMap::from_iter(['B', 'C', 'A', 'D']) // *not* reindexed
    );
    assert_eq!(
        f2.rewrite(&id2_plan),
        DenseNatMap::from_iter(['X', 'Y', 'W', 'Z']) // *not* reindexed
    );
    assert_eq!(
        f3.rewrite(&id2_plan),
        DenseNatMap::from_iter(['W', 'X', 'Y', 'Z']));
    assert_eq!(
        f4.rewrite(&id2_plan),
        BTreeMap::from_iter([('!', Id::from(0))]) // Id is *not* rewritten
    );
    assert_eq!(
        f5.rewrite(&id2_plan),
        BTreeMap::from_iter([(Id::from(0), '!')]) // Id is *not* rewritten
    );
}
