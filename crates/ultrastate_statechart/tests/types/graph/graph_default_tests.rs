// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Graph`'s default.

use ultrastate_statechart::Graph;

#[test]
fn the_default_graph_has_no_row() {
    assert!(Graph::<4>::default().rows().is_empty());
}
