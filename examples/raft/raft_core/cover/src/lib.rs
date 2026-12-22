// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Raft's generated cluster explored by a covering search.
//!
//! The network of `RaftCluster.tla` holds every message ever sent, and a server's step does not
//! see it. So of two states that differ only in the network, the one with more messages can do all
//! that the other can: it *covers* the other. [`RaftCovering`] states this for the generated
//! cluster, and [`Comparison`] holds the search to a full exploration where that is possible.

mod types;

pub use types::{Comparison, RaftCovering};
