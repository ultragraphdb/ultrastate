// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`), Apache-2.0.

//! What an exploration of a world explores: real code, stepped by a driver
//! whose every random decision is asked of a chooser.

use crate::{Bounds, Chooser, Digester, Seen, Stepped};

/// A world of real code, and the driver that steps it.
///
/// Every random decision the world makes is asked of its [`Chooser`]. The
/// explorer ([`explore`](crate::explore), [`explore_cloned`](crate::explore_cloned))
/// builds one world with a scripted chooser and tries every answer to every
/// decision within the [`Bounds`]. Between two steps the world is at a
/// *quiet point*, whose [`digest`](Scenario::digest) merges the lists of
/// answers that reach it.
pub trait Scenario {
    /// The world of one run: the code under test and the driver's
    /// bookkeeping, the chooser among them.
    type World;

    /// A fresh world whose every random decision is asked of `chooser`.
    /// The build asks the chooser nothing: a choice among initial states
    /// is the first step's.
    fn build(&self, chooser: Chooser) -> Self::World;

    /// The chooser `world` asks.
    fn chooser<'w>(&self, world: &'w Self::World) -> &'w Chooser;

    /// The chooser `world` asks, to give it answers.
    fn chooser_mut<'w>(&self, world: &'w mut Self::World) -> &'w mut Chooser;

    /// One step of the driver: one event handled, or one move of time.
    fn step(&self, world: &mut Self::World) -> Stepped;

    /// Everything in `world` that can change what it does next, and
    /// nothing that only records how it was reached
    /// ([`Digest`](crate::Digest)).
    fn digest(&self, world: &Self::World, d: &mut Digester);

    /// Whether `a` and `b` are the same in everything that can change what
    /// they do next, compared whole: what the digest folds, field by field.
    /// The merge audit asks it of the two worlds of each first merge.
    ///
    /// `None` for worlds that cannot be compared whole, such as those that
    /// hold objects with no equality: the audit then compares what they do
    /// instead, as [`Bounds::audit`] says. A scenario gives `None` for
    /// every two of its worlds or for none: once it has, later merges are
    /// audited by behaviour without being asked.
    fn same(&self, a: &Self::World, b: &Self::World) -> Option<bool>;

    /// What `world` shows at a quiet point: invariants broken, cases
    /// reached, whether it has settled.
    fn seen(&self, world: &Self::World) -> Seen;

    /// The invariants' names, by index: each must hold at every quiet
    /// point.
    fn invariants(&self) -> &'static [&'static str] {
        &[]
    }

    /// The cases' names, by index: each must be reached by some run.
    fn cases(&self) -> &'static [&'static str] {
        &[]
    }

    /// How far to look.
    fn bounds(&self) -> Bounds;
}
