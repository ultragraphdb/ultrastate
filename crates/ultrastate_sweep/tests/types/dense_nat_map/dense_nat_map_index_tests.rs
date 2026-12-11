// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A dense map read, written and iterated by key.

use ultrastate_sweep::{DenseNatMap, Id};

fn id(index: usize) -> Id {
    Id::from(index)
}

#[test]
fn reads_and_writes_by_key() {
    let mut map: DenseNatMap<Id, char> = DenseNatMap::default();
    assert!(map.is_empty());
    assert_eq!(map.insert(id(0), 'a'), None);
    assert_eq!(map.insert(id(1), 'b'), None);
    assert_eq!(map.insert(id(0), 'c'), Some('a'));
    assert_eq!(map.len(), 2);
    assert!(!map.is_empty());
    assert_eq!(map.get(id(1)), Some(&'b'));
    assert_eq!(map.get(id(2)), None);
    assert_eq!(map[id(0)], 'c');
    map[id(1)] = 'd';
    assert_eq!(map.values().copied().collect::<String>(), "cd");
    assert_eq!(
        map.iter()
            .map(|(k, v)| (usize::from(k), *v))
            .collect::<Vec<_>>(),
        vec![(0, 'c'), (1, 'd')]
    );
}

#[test]
fn collects_pairs_in_any_order() {
    let map: DenseNatMap<Id, char> = [(id(1), 'b'), (id(0), 'a')].into_iter().collect();
    assert_eq!(map, DenseNatMap::from(vec!['a', 'b']));
}

#[test]
#[should_panic(expected = "Invalid key at index. index=2, expected_index=1")]
fn refuses_pairs_with_a_gap() {
    let _map: DenseNatMap<Id, char> = [(id(0), 'a'), (id(2), 'c')].into_iter().collect();
}
