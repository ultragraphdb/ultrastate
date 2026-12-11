// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A hash map hashed and compared regardless of insertion order.

use std::collections::hash_map::DefaultHasher;
use std::hash::{BuildHasherDefault, Hash, Hasher};
use ultrastate_sweep::{HashableHashMap, Id, Rewrite, RewritePlan};

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn map_of(entries: &[(&'static str, u8)]) -> HashableHashMap<&'static str, u8> {
    entries.iter().copied().collect()
}

#[test]
fn different_hash_if_items_differ() {
    let first = map_of(&[("one", 1), ("two", 2), ("three", 3)]);
    let same_keys = map_of(&[("one", 4), ("two", 5), ("three", 6)]);
    let same_values = map_of(&[("four", 1), ("five", 2), ("six", 3)]);
    assert_ne!(hash_of(&first), hash_of(&same_keys));
    assert_ne!(hash_of(&first), hash_of(&same_values));
    assert_ne!(hash_of(&same_keys), hash_of(&same_values));
}

#[test]
fn insertion_order_is_irrelevant() {
    let mut first = HashableHashMap::new();
    for (key, value) in [("one", 1), ("two", 2), ("three", 3)] {
        let _previous = first.insert(key, value);
    }
    let mut second = HashableHashMap::with_capacity(3);
    for (key, value) in [("three", 3), ("one", 1), ("two", 2)] {
        let _previous = second.insert(key, value);
    }
    assert_eq!(hash_of(&first), hash_of(&second));
    assert_eq!(first, second);
    assert_eq!(first.partial_cmp(&second), Some(std::cmp::Ordering::Equal));
}

#[test]
fn can_hash_map_of_maps() {
    let mut map = HashableHashMap::new();
    let _previous = map.insert("key", map_of(&[("key", 1)]));
    assert_eq!(hash_of(&map), hash_of(&map.clone()));
}

#[test]
fn orders_by_hash_and_writes_as_a_map() {
    let small = map_of(&[("a", 1)]);
    let large = map_of(&[("a", 1), ("b", 2)]);
    assert_ne!(small.cmp(&large), std::cmp::Ordering::Equal);
    assert_eq!(format!("{small:?}"), "{\"a\": 1}");
    assert_eq!((&small).into_iter().count(), 1);
}

#[test]
fn takes_a_hasher() {
    type Hashing = BuildHasherDefault<DefaultHasher>;
    let mut map = HashableHashMap::<u8, u8, Hashing>::with_hasher(Hashing::default());
    let _previous = map.insert(1, 1);
    let other = HashableHashMap::<u8, u8, Hashing>::with_capacity_and_hasher(1, Hashing::default());
    assert_ne!(map, other);
    assert_eq!(HashableHashMap::<u8, u8, Hashing>::default(), other);
}

#[test]
fn rewrites_its_entries() {
    let map: HashableHashMap<Id, Id> = [(Id::from(0_usize), Id::from(1_usize))]
        .into_iter()
        .collect();
    let plan = RewritePlan::<Id, _>::from_values_to_sort(&['b', 'a']);
    let renamed: HashableHashMap<Id, Id> = [(Id::from(1_usize), Id::from(0_usize))]
        .into_iter()
        .collect();
    assert_eq!(map.rewrite(&plan), renamed);
}
