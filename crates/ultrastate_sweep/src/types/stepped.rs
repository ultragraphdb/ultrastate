// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`), Apache-2.0.

//! What a step of a world came to.

/// What a step of a [`Scenario`](crate::Scenario)'s world came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stepped {
    /// There is more to do.
    Going,
    /// The run is over.
    Ended,
}
