// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// The representatives of an abstracted arm: the positions of the fields of `Node` its
/// abstracted calls read, those among them the arm also reads outside the calls, those it reads
/// only there, and the representative nodes as indexes over the first, ascending, each with its
/// class, the values its calls and the fields shared take.
pub(crate) struct Representatives {
    pub called: Vec<usize>,
    pub shared: Vec<usize>,
    pub free: Vec<usize>,
    pub nodes: Vec<(u128, Vec<String>)>,
}
