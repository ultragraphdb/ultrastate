// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Unhandled`'s getters, and of the `Counts` getters that give them.

use ultrastate_statechart::{Cover, Graph, Outcome, Signal, COVER_ON};

ultrastate_statechart::signals! {
    /// The signals.
    pub enum Sig { X, Y }
}

const G: Graph<3> = Graph::<3>::new()
    .top("a", "")
    .place("a", "")
    .on(&["X"], Outcome::Internal, "", "")
    .checked();

static COVER: Cover<3, 2> = Cover::new(<Sig as Signal>::name);

#[test]
fn an_unhandled_pair_gives_its_leaf_signal_place_and_count() {
    COVER.miss(0, Sig::Y.index(), Sig::COUNT);
    COVER.miss(0, Sig::Y.index(), Sig::COUNT);
    let counts = COVER.read(&G);
    assert_eq!(counts.rows().len(), 3);
    if !COVER_ON {
        assert!(counts.unhandled().is_empty());
        return;
    }
    let pair = counts.unhandled()[0];
    assert_eq!((pair.leaf(), pair.signal()), ("a", "Y"));
    assert_eq!((pair.at(), pair.count()), ((0, 1), 2));
}
