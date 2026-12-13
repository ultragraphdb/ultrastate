// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::value_domain::ValueDomain;

/// What the check of one arm varies: the positions of the fields of `Node` it reads, and the
/// events of its tag.
pub(crate) struct ArmPlan {
    pub support: Vec<usize>,
    pub events: ValueDomain,
}
