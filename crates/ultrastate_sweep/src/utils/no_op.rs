// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Whether an actor's handling of an event changed nothing.

use crate::{Actor, Command, Out};
use std::borrow::Cow;

/// Whether a handler left the actor's state borrowed and asked for no
/// command: the event changed nothing.
#[expect(
    clippy::ptr_arg,
    reason = "whether the state is borrowed is what is asked"
)]
pub fn is_no_op<A: Actor>(state: &Cow<'_, A::State>, out: &Out<A>) -> bool {
    matches!(state, Cow::Borrowed(_)) && out.is_empty()
}

/// Whether a timer's handler left the actor's state borrowed and asked only
/// to set `timer` again: the expiry changed nothing.
#[expect(
    clippy::ptr_arg,
    reason = "whether the state is borrowed is what is asked"
)]
pub fn is_no_op_with_timer<A: Actor>(
    state: &Cow<'_, A::State>,
    out: &Out<A>,
    timer: &A::Timer,
) -> bool {
    let resets =
        |command: &Command<_, _, _, _>| matches!(command, Command::SetTimer(t, _) if t == timer);
    matches!(state, Cow::Borrowed(_)) && out.len() == 1 && out.iter().any(resets)
}
