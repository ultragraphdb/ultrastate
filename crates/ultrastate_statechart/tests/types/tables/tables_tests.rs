// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Tables`' getters.

use ultrastate_statechart::{Graph, Outcome, NO_ROW};

const G: Graph<5> = Graph::<5>::new()
    .top("a", "")
    .place("a", "")
    .begin("b", "")
    .place("b", "a")
    .on(&["X"], Outcome::Internal, "", "")
    .checked();

#[test]
fn a_states_rows_are_found_by_its_number() {
    let t = G.tables::<2>();
    assert_eq!((t.row(0), t.row(1)), (1, 3));
    assert_eq!((t.initial_row(0), t.initial_row(1)), (2, NO_ROW));
}
