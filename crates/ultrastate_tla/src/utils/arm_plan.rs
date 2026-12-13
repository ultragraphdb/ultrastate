// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils::value_domain::ValueDomain;

/// What the check of one arm of `Step` varies: the arm's position in the `CASE`, the fields of
/// `Node` it reads, by position, and the events of its tag.
pub(crate) struct ArmPlan {
    pub index: usize,
    pub support: Vec<usize>,
    pub events: ValueDomain,
}
