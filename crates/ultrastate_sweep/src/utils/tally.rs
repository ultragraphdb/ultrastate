// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The walk's counts, which its report shows.

/// The walk's counts; [`ExploreReport`](crate::ExploreReport) says what
/// each one is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Tally {
    pub(crate) states: usize,
    pub(crate) events: usize,
    pub(crate) tried: usize,
    pub(crate) steps: usize,
    pub(crate) rerun: usize,
    pub(crate) copies: usize,
    pub(crate) audits: usize,
    pub(crate) recorded: usize,
    pub(crate) answers: usize,
    pub(crate) depth: usize,
}
