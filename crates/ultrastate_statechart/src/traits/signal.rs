// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The signals of a machine.

/// The signals of a machine: an enum of its user's.
pub trait Signal: Copy {
    /// How many signals there are.
    const COUNT: usize;
    /// The signal's index, below [`Signal::COUNT`].
    fn index(self) -> usize;
    /// The name of the signal of index `index`.
    fn name(index: usize) -> &'static str;
}
