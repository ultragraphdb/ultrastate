// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (the chooser of `longshore_common`),
// Apache-2.0.

//! What a decision asked.

use crate::{Fault, Kind};

/// What a decision of a scripted chooser asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Asked {
    /// Whether this fault fires; answer 1 fires it.
    Fault(Fault),
    /// Which of several outcomes of this kind happens.
    Draw(Kind),
}
