// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A copy of a world kept by replay.

use crate::Chooser;

/// A copy of a world kept by replay: the answers and the steps that lead
/// to it from a fresh world, its digest, and its chooser as it stood
/// there.
pub(crate) struct ReplayCopy {
    pub(crate) answers: Vec<u16>,
    pub(crate) steps: u32,
    pub(crate) quiet: u128,
    pub(crate) chooser: Chooser,
}
