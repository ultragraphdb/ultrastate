// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! An event of a machine.

use crate::Signal;

/// An event of a machine: it gives its signal.
pub trait Event {
    /// The machine's signals.
    type Signal: Signal;
    /// The event's signal.
    fn signal(&self) -> Self::Signal;
}
