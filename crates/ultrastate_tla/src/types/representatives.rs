// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// The representatives of an abstracted arm: the positions of the fields of `Node` its
/// abstracted calls read, those the arm reads besides them, and the representative nodes as
/// indexes over the first, ascending.
pub(crate) struct Representatives {
    pub called: Vec<usize>,
    pub free: Vec<usize>,
    pub nodes: Vec<u128>,
}
