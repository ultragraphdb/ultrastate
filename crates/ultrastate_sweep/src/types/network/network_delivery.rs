// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A message sent, delivered or dropped.

use crate::{Envelope, HashableHashMap, Id, Network};
use std::collections::{btree_map, hash_map, BTreeMap, VecDeque};
use std::hash::Hash;

impl<Msg: Eq + Hash> Network<Msg> {
    /// Puts `envelope` in flight.
    pub(crate) fn send(&mut self, envelope: Envelope<Msg>) {
        match self {
            Network::UnorderedDuplicating(set, _) => {
                let _: bool = set.insert(envelope);
            }
            Network::UnorderedNonDuplicating(multiset) => {
                *multiset.entry(envelope).or_insert(0) += 1;
            }
            Network::Ordered(map) => {
                let (src, dst) = (envelope.src(), envelope.dst());
                map.entry((src, dst))
                    .or_insert_with(|| VecDeque::with_capacity(1))
                    .push_back(envelope.into_msg());
            }
        }
    }

    /// Delivers `envelope`: a duplicating network keeps it in flight and
    /// remembers it as the last delivered; the others take one copy out.
    /// Returns whether `envelope` was in flight; if not, leaves the network
    /// unchanged.
    pub(crate) fn on_deliver(&mut self, envelope: Envelope<Msg>) -> bool {
        match self {
            Network::UnorderedDuplicating(set, last_msg) => {
                let in_flight = set.contains(&envelope);
                if in_flight {
                    *last_msg = Some(envelope);
                }
                in_flight
            }
            Network::UnorderedNonDuplicating(multiset) => take_out_of_multiset(multiset, envelope),
            Network::Ordered(map) => take_out_of_flow(map, &envelope),
        }
    }

    /// Drops `envelope`: takes one copy of it out of flight. Returns whether
    /// `envelope` was in flight; if not, leaves the network unchanged.
    pub(crate) fn on_drop(&mut self, envelope: Envelope<Msg>) -> bool {
        match self {
            Network::UnorderedDuplicating(set, _) => set.remove(&envelope),
            Network::UnorderedNonDuplicating(multiset) => take_out_of_multiset(multiset, envelope),
            Network::Ordered(map) => take_out_of_flow(map, &envelope),
        }
    }
}

/// Takes one copy of `envelope` out of `multiset`; returns whether it held
/// one.
fn take_out_of_multiset<Msg: Eq + Hash>(
    multiset: &mut HashableHashMap<Envelope<Msg>, usize>,
    envelope: Envelope<Msg>,
) -> bool {
    match multiset.entry(envelope) {
        hash_map::Entry::Occupied(mut entry) if *entry.get() > 1 => *entry.get_mut() -= 1,
        hash_map::Entry::Occupied(entry) => {
            let _: usize = entry.remove();
        }
        hash_map::Entry::Vacant(_) => return false,
    }
    true
}

/// Takes the first copy of `envelope` out of its flow in `map`; a flow left
/// empty is removed, so that taking out is the inverse of sending. Returns
/// whether the flow held a copy.
fn take_out_of_flow<Msg: Eq>(
    map: &mut BTreeMap<(Id, Id), VecDeque<Msg>>,
    envelope: &Envelope<Msg>,
) -> bool {
    let btree_map::Entry::Occupied(mut flow) = map.entry((envelope.src(), envelope.dst())) else {
        return false;
    };
    let Some(index) = flow.get().iter().position(|msg| msg == envelope.msg()) else {
        return false;
    };
    if flow.get().len() > 1 {
        let _: Option<Msg> = flow.get_mut().remove(index);
    } else {
        let _: VecDeque<Msg> = flow.remove();
    }
    true
}
