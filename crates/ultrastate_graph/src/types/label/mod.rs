// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A row's name as text.

mod label_display;

use crate::{Graph, Tran};

/// A row's name as text: `state`, `state.initial`, `state.history`,
/// `state.entry`, `state.exit`, or `state.SIGNAL[guard][else]`.
#[derive(Clone, Copy, Debug)]
pub struct Label<'a, const N: usize> {
    pub(crate) graph: &'a Graph<N>,
    pub(crate) tran: Tran,
}
