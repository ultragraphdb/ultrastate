// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A hash set hashed and compared regardless of insertion order.

use std::collections::hash_map::DefaultHasher;
use std::hash::{BuildHasherDefault, Hash, Hasher};
use ultrastate_sweep::{HashableHashSet, Id, Rewrite, RewritePlan};

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn set_of(members: &[&'static str]) -> HashableHashSet<&'static str> {
    members.iter().copied().collect()
}

#[test]
fn different_hash_if_items_differ() {
    assert_ne!(
        hash_of(&set_of(&["one", "two", "three"])),
        hash_of(&set_of(&["four", "five", "six"]))
    );
}

#[test]
fn insertion_order_is_irrelevant() {
    let mut first = HashableHashSet::new();
    for member in ["one", "two", "three"] {
        let _inserted = first.insert(member);
    }
    let mut second = HashableHashSet::with_capacity(3);
    for member in ["three", "one", "two"] {
        let _inserted = second.insert(member);
    }
    assert_eq!(hash_of(&first), hash_of(&second));
    assert_eq!(first, second);
    assert_eq!(first.cmp(&second), std::cmp::Ordering::Equal);
    assert_eq!(first.partial_cmp(&second), Some(std::cmp::Ordering::Equal));
}

#[test]
fn can_hash_set_of_sets() {
    // A set of sets borrows the hashing buffer while it is borrowed.
    let mut set = HashableHashSet::new();
    let _inserted = set.insert(set_of(&["value"]));
    assert_eq!(hash_of(&set), hash_of(&set.clone()));
}

#[test]
fn orders_by_hash_and_writes_as_a_set() {
    let small = set_of(&["a"]);
    let large = set_of(&["a", "b"]);
    assert_ne!(small.cmp(&large), std::cmp::Ordering::Equal);
    assert_eq!(format!("{:?}", set_of(&["a"])), "{\"a\"}");
    assert_eq!((&small).into_iter().count(), 1);
}

#[test]
fn takes_a_hasher() {
    type Hashing = BuildHasherDefault<DefaultHasher>;
    let mut set = HashableHashSet::<u8, Hashing>::with_hasher(Hashing::default());
    let _inserted = set.insert(1);
    let other = HashableHashSet::<u8, Hashing>::with_capacity_and_hasher(1, Hashing::default());
    assert_ne!(set, other);
    assert_eq!(HashableHashSet::<u8, Hashing>::default(), other);
}

#[test]
fn rewrites_its_members() {
    let set: HashableHashSet<Id> = Id::vec_from([0_usize, 1]).into_iter().collect();
    let plan = RewritePlan::<Id, _>::from_values_to_sort(&['b', 'a']);
    assert_eq!(set.rewrite(&plan), set);
    let single: HashableHashSet<Id> = Id::vec_from([0_usize]).into_iter().collect();
    let renamed: HashableHashSet<Id> = Id::vec_from([1_usize]).into_iter().collect();
    assert_eq!(single.rewrite(&plan), renamed);
}
