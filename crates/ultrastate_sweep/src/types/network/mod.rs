// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The messages in flight between actors, under one of three delivery
//! semantics.

mod network_delivery;
mod network_from_str;
mod network_rewrite;

use crate::utils::fingerprint::stable_build_hasher;
use crate::{Envelope, HashableHashMap, HashableHashSet, Id, NetworkDeliverableIter, NetworkIter};
use std::collections::{BTreeMap, VecDeque};
use std::hash::Hash;

/// The messages in flight in an [`ActorModel`](crate::ActorModel).
///
/// The unordered networks keep their sets with fixed hash seeds, so that
/// they iterate in the same order in every run.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Network<Msg: Eq + Hash> {
    /// Any message may be delivered, in any order, any number of times: a
    /// delivered message stays in flight. The last message delivered is
    /// kept, so that a delivery that changes no actor still changes the
    /// state.
    UnorderedDuplicating(HashableHashSet<Envelope<Msg>>, Option<Envelope<Msg>>),
    /// Any message may be delivered, in any order, once for each time it was
    /// sent.
    UnorderedNonDuplicating(HashableHashMap<Envelope<Msg>, usize>),
    /// The messages from one actor to another are delivered in the order
    /// sent, each once; flows between different pairs interleave.
    Ordered(BTreeMap<(Id, Id), VecDeque<Msg>>),
}

impl<Msg: Eq + Hash> Network<Msg> {
    /// An ordered network holding `envelopes`.
    pub fn new_ordered(envelopes: impl IntoIterator<Item = Envelope<Msg>>) -> Self {
        Self::Ordered(BTreeMap::new()).with(envelopes)
    }

    /// An unordered duplicating network holding `envelopes`, with
    /// `last_msg` as the last message delivered.
    pub fn new_unordered_duplicating_with_last_msg(
        envelopes: impl IntoIterator<Item = Envelope<Msg>>,
        last_msg: Option<Envelope<Msg>>,
    ) -> Self {
        Self::UnorderedDuplicating(
            HashableHashSet::with_hasher(stable_build_hasher()),
            last_msg,
        )
        .with(envelopes)
    }

    /// An unordered duplicating network holding `envelopes`.
    pub fn new_unordered_duplicating(envelopes: impl IntoIterator<Item = Envelope<Msg>>) -> Self {
        Self::new_unordered_duplicating_with_last_msg(envelopes, None)
    }

    /// An unordered nonduplicating network holding `envelopes`.
    pub fn new_unordered_nonduplicating(
        envelopes: impl IntoIterator<Item = Envelope<Msg>>,
    ) -> Self {
        Self::UnorderedNonDuplicating(HashableHashMap::with_hasher(stable_build_hasher()))
            .with(envelopes)
    }

    /// The names [`str::parse`] takes, one for each kind of network.
    pub fn names() -> Vec<&'static str> {
        vec![
            "ordered",
            "unordered_duplicating",
            "unordered_nonduplicating",
        ]
    }

    /// Every message in flight, each as many times as it is in flight.
    pub fn iter_all(&self) -> NetworkIter<'_, Msg> {
        NetworkIter::new(self)
    }

    /// The messages that may be delivered next: every message of an
    /// unordered network, once each; the first of each flow of an ordered
    /// one.
    pub fn iter_deliverable(&self) -> NetworkDeliverableIter<'_, Msg> {
        NetworkDeliverableIter::new(self)
    }

    /// The number of messages in flight, each counted as many times as it
    /// is in flight.
    pub fn len(&self) -> usize {
        match self {
            Network::UnorderedDuplicating(set, _) => set.len(),
            Network::UnorderedNonDuplicating(multiset) => multiset.values().sum(),
            Network::Ordered(map) => map.values().map(VecDeque::len).sum(),
        }
    }

    /// Whether no message is in flight.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn with(mut self, envelopes: impl IntoIterator<Item = Envelope<Msg>>) -> Self {
        for envelope in envelopes {
            self.send(envelope);
        }
        self
    }
}
