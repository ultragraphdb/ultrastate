// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// Which `TLA-core` the walk checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    /// A node specification: its step is a pure operator, so primes are refused.
    Node,
    /// A cluster specification: `Init` and `Next` prime its variables.
    Cluster,
}
