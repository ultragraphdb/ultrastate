// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Every message in flight in a network.

use crate::{Envelope, Id, Network};
use std::collections::{btree_map, hash_map, hash_set, vec_deque, VecDeque};
use std::hash::Hash;

/// Every message in flight in a [`Network`], each as many times as it is in
/// flight ([`Network::iter_all`]).
pub struct NetworkIter<'a, Msg>(Inner<'a, Msg>);

enum Inner<'a, Msg> {
    UnorderedDuplicating(hash_set::Iter<'a, Envelope<Msg>>),
    UnorderedNonDuplicating {
        repeat: Option<(Envelope<&'a Msg>, usize)>,
        entries: hash_map::Iter<'a, Envelope<Msg>, usize>,
    },
    Ordered {
        flow: Option<(Id, Id, vec_deque::Iter<'a, Msg>)>,
        flows: btree_map::Iter<'a, (Id, Id), VecDeque<Msg>>,
    },
}

impl<'a, Msg: Eq + Hash> NetworkIter<'a, Msg> {
    /// The messages in flight in `network`.
    pub(crate) fn new(network: &'a Network<Msg>) -> Self {
        Self(match network {
            Network::UnorderedDuplicating(set, _) => Inner::UnorderedDuplicating(set.iter()),
            Network::UnorderedNonDuplicating(multiset) => Inner::UnorderedNonDuplicating {
                repeat: None,
                entries: multiset.iter(),
            },
            Network::Ordered(map) => Inner::Ordered {
                flow: None,
                flows: map.iter(),
            },
        })
    }
}

impl<'a, Msg> Iterator for NetworkIter<'a, Msg> {
    type Item = Envelope<&'a Msg>;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.0 {
            Inner::UnorderedDuplicating(set) => set.next().map(Envelope::borrowed),
            Inner::UnorderedNonDuplicating { repeat, entries } => {
                if let Some((envelope, count)) = repeat {
                    let envelope = *envelope;
                    *count -= 1;
                    if *count == 0 {
                        *repeat = None;
                    }
                    return Some(envelope);
                }
                let (envelope, count) = entries.next()?;
                let envelope = envelope.borrowed();
                if *count > 1 {
                    *repeat = Some((envelope, *count - 1));
                }
                Some(envelope)
            }
            Inner::Ordered { flow, flows } => loop {
                if let Some((src, dst, messages)) = flow {
                    if let Some(msg) = messages.next() {
                        return Some(Envelope::new(*src, *dst, msg));
                    }
                }
                let (&(src, dst), messages) = flows.next()?;
                *flow = Some((src, dst, messages.iter()));
            },
        }
    }
}
