// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A model whose states can stand for others.

use crate::Model;
use std::hash::Hash;

/// A [`Model`] some of whose states *cover* others, so that a
/// [`CoveringSearch`](crate::CoveringSearch) can leave the covered ones out.
///
/// A state splits into a *control*, compared by equality, and a rest, compared by an order. In a
/// distributed protocol the rest is typically the set of all messages ever sent, and a state covers
/// another that differs from it only in having fewer of them.
///
/// The search reports the [`Covering::preserved`] properties as holding in every reachable state.
/// That is sound when the model satisfies the conditions below. **The search does not check
/// them**: argue each one for the model, and compare the search with a full run
/// ([`Model::checker`]) where the model is small enough for one.
///
/// Let `b` cover `a`, both of one control and within the boundary.
///
/// 1. **Order.** Every state covers itself, and what covers `b` covers `a`.
/// 2. **Step.** For each next state `a'` of `a` within the boundary, `b` has a next state within
///    the boundary that covers `a'`, or `b` covers `a'` itself.
/// 3. **Preserved.** Each property named by [`Covering::preserved`] that holds in `b` holds in `a`.
pub trait Covering: Model {
    /// The part of a state that a covering state shares with those it covers.
    type Control: Eq + Hash;

    /// The control of `state`.
    fn control(&self, state: &Self::State) -> Self::Control;

    /// Whether `covering` covers `covered`. The search asks it only of two states of equal
    /// control.
    fn covers(&self, covering: &Self::State, covered: &Self::State) -> bool;

    /// The rank of `state`: the search expands a state of the largest rank first. By default every
    /// state has the same.
    ///
    /// It decides how fast the search is, not what it finds. A state covered before its turn is
    /// never expanded, so a state should have a larger rank than those it covers, as the number of
    /// messages in the network gives.
    fn rank(&self, _state: &Self::State) -> usize {
        0
    }

    /// The names of the `always` properties that hold in a state whenever they hold in one that
    /// covers it. The report names every other property as not covered.
    fn preserved(&self) -> Vec<&'static str>;
}
