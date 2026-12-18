// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the walk's world answers a decision past its list.

use crate::{Decision, Prng, Script};
use std::cell::Cell;

thread_local! {
    /// The sequence the walk's world on this thread answers from, while an
    /// audit run follows it on with seeded answers.
    static SEQUENCE: Cell<Option<Prng>> = const { Cell::new(None) };
}

/// Answer the decisions the walk's world on this thread asks past its list
/// from the sequence `seed` gives, as a script made to go
/// [`beyond`](Script::beyond) does; from 0 again when `None`.
pub(crate) fn follow_on(seed: Option<u64>) {
    SEQUENCE.set(seed.map(Prng::new));
}

/// The answer of the walk's world to `decision`, asked past its list: 0,
/// or the next of the sequence set by [`follow_on`].
pub(crate) fn past_the_list(decision: Decision, _: &Script) -> u16 {
    let Some(mut sequence) = SEQUENCE.take() else {
        return 0;
    };
    let answer = sequence.below(u64::from(decision.answers())) as u16;
    SEQUENCE.set(Some(sequence));
    answer
}
