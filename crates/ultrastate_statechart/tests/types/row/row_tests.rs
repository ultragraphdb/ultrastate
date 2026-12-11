// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Row`'s getters.

use ultrastate_statechart::{Graph, Kind, Memory, Outcome, NO_ROW};

const G: Graph<6> = Graph::<6>::new()
    .top("a", "go")
    .place("a", "")
    .begin("b", "")
    .recall(Memory::Deep, "b")
    .place("b", "a")
    .on(&["X", "Y"], Outcome::Target, "b", "act")
    .checked();

#[test]
fn a_rows_getters_give_what_its_builder_and_the_checker_set() {
    let rows = G.rows();
    let top = rows[0];
    assert_eq!(
        (top.kind(), top.target(), top.action()),
        (Kind::Initial, "a", "go")
    );
    assert_eq!((top.owner(), top.to()), (NO_ROW, 1));
    let b = rows[4];
    assert_eq!(
        (b.name(), b.parent(), b.up(), b.level(), b.ordinal()),
        ("b", "a", 1, 1, 1)
    );
    let history = rows[3];
    assert_eq!(
        (history.memory(), history.outcome()),
        (Memory::Deep, Outcome::Target)
    );
    let on = rows[5];
    assert_eq!(
        (on.name(), on.triggers(), on.depth()),
        ("X", &["X", "Y"][..], 0)
    );
    assert_eq!(on.owner(), 4);
}
