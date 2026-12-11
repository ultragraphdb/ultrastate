// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The messages a network may deliver next.

use crate::{Envelope, Id, Network};
use std::collections::{btree_map, hash_map, hash_set, VecDeque};
use std::hash::Hash;

/// The messages a [`Network`] may deliver next
/// ([`Network::iter_deliverable`]): every distinct message of an unordered
/// network, the first message of each flow of an ordered one.
pub struct NetworkDeliverableIter<'a, Msg>(Inner<'a, Msg>);

enum Inner<'a, Msg> {
    UnorderedDuplicating(hash_set::Iter<'a, Envelope<Msg>>),
    UnorderedNonDuplicating(hash_map::Keys<'a, Envelope<Msg>, usize>),
    Ordered(btree_map::Iter<'a, (Id, Id), VecDeque<Msg>>),
}

impl<'a, Msg: Eq + Hash> NetworkDeliverableIter<'a, Msg> {
    /// The messages `network` may deliver next.
    pub(crate) fn new(network: &'a Network<Msg>) -> Self {
        Self(match network {
            Network::UnorderedDuplicating(set, _) => Inner::UnorderedDuplicating(set.iter()),
            Network::UnorderedNonDuplicating(multiset) => {
                Inner::UnorderedNonDuplicating(multiset.keys())
            }
            Network::Ordered(map) => Inner::Ordered(map.iter()),
        })
    }
}

impl<'a, Msg> Iterator for NetworkDeliverableIter<'a, Msg> {
    type Item = Envelope<&'a Msg>;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.0 {
            Inner::UnorderedDuplicating(set) => set.next().map(Envelope::borrowed),
            Inner::UnorderedNonDuplicating(keys) => keys.next().map(Envelope::borrowed),
            Inner::Ordered(flows) => loop {
                // A flow is never empty: taking out its last message removes
                // it. An empty one is skipped all the same.
                let (&(src, dst), messages) = flows.next()?;
                if let Some(msg) = messages.front() {
                    return Some(Envelope::new(src, dst, msg));
                }
            },
        }
    }
}
