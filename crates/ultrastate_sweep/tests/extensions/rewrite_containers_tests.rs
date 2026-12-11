// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Identifiers rewritten in each standard container, and kept in scalars.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;
use ultrastate_sweep::{Envelope, Id, Network, Rewrite, RewritePlan};

fn id(index: usize) -> Id {
    Id::from(index)
}

/// The plan that swaps identifiers 0 and 1.
fn swap() -> RewritePlan<Id, ultrastate_sweep::DenseNatMap<Id, Id>> {
    RewritePlan::from_values_to_sort(&['b', 'a'])
}

#[test]
fn rewrites_each_container() {
    let plan = swap();
    assert_eq!((id(0), 7_u8).rewrite(&plan), (id(1), 7));
    assert_eq!(Arc::new(id(0)).rewrite(&plan), Arc::new(id(1)));
    assert_eq!(Some(id(1)).rewrite(&plan), Some(id(0)));
    assert_eq!(
        BTreeSet::from([id(0)]).rewrite(&plan),
        BTreeSet::from([id(1)])
    );
    assert_eq!(
        BTreeMap::from([(id(0), id(0))]).rewrite(&plan),
        BTreeMap::from([(id(1), id(1))])
    );
    assert_eq!(
        VecDeque::from([id(0), id(1)]).rewrite(&plan),
        VecDeque::from([id(1), id(0)])
    );
    assert_eq!("text".to_owned().rewrite(&plan), "text");
    assert_eq!(1.5_f64.rewrite(&plan).to_bits(), 1.5_f64.to_bits());
}

#[test]
fn rewrites_each_network() {
    let plan = swap();
    let sends = || [Envelope::new(id(0), id(1), 'x')];
    let renamed = || [Envelope::new(id(1), id(0), 'x')];
    assert_eq!(
        Network::new_ordered(sends()).rewrite(&plan),
        Network::new_ordered(renamed())
    );
    assert_eq!(
        Network::new_unordered_nonduplicating(sends()).rewrite(&plan),
        Network::new_unordered_nonduplicating(renamed())
    );
}

#[test]
fn a_plan_writes_out_its_state() {
    let plan = swap();
    assert!(format!("{plan:?}").starts_with("RewritePlan { S: "));
    assert_eq!(plan.rewrite(&id(0)), id(1));
}
