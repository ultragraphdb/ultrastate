// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Helpers for actors written for an actor model.

use crate::Id;
use std::ops::Range;
use std::time::Duration;

/// A timer duration for a model, whose timers ignore durations: zero.
pub fn model_timeout() -> Range<Duration> {
    Duration::from_micros(0)..Duration::from_micros(0)
}

/// The identifiers `0..count` other than `self_ix`: the peers of actor
/// `self_ix` in a model of `count` actors.
pub fn model_peers(self_ix: usize, count: usize) -> Vec<Id> {
    (0..count).filter(|j| *j != self_ix).map(Id::from).collect()
}

/// The number of nodes that form a majority of a cluster of
/// `cluster_size`.
pub fn majority(cluster_size: usize) -> usize {
    cluster_size / 2 + 1
}

/// The members of `other_ids` other than `self_id`.
pub fn peer_ids<'a, T: PartialEq + 'static>(
    self_id: T,
    other_ids: impl IntoIterator<Item = &'a T>,
) -> impl Iterator<Item = &'a T> {
    other_ids.into_iter().filter(move |id| **id != self_id)
}
