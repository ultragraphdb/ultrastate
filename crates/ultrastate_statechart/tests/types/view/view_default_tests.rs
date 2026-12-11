// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `View`'s default.

use crate::utils_tests::charts::every::GRAPH;
use ultrastate_statechart::{draw, View};

#[test]
fn the_default_view_shows_everything() {
    let rows = GRAPH.rows();
    assert_eq!(draw(rows, &View::default()), draw(rows, &View::new()));
}
