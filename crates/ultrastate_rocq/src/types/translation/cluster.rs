// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::ir::Set;

/// What the specification of a cluster has beside the nodes, and that of a single machine lacks.
#[derive(Clone, Debug)]
pub(crate) struct Cluster {
    /// The state variable of the network.
    pub(crate) net: String,
    /// The field of a message that names its addressee.
    pub(crate) address: String,
    /// The set of the nodes' identities.
    pub(crate) node_ids: Set,
}
