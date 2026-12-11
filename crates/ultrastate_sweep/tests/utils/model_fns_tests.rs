// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Majorities, peers and timers for actors in a model.

use std::time::Duration;
use ultrastate_sweep::{majority, model_peers, model_timeout, peer_ids, Id};

#[test]
fn majority_is_computed_correctly() {
    assert_eq!(majority(1), 1);
    assert_eq!(majority(2), 2);
    assert_eq!(majority(3), 2);
    assert_eq!(majority(4), 3);
    assert_eq!(majority(5), 3);
}

#[test]
fn peer_ids_are_computed_correctly() {
    let ids: Vec<Id> = (0..3_usize).map(Id::from).collect();
    assert_eq!(
        peer_ids(ids[1], &ids).collect::<Vec<&Id>>(),
        vec![&Id::from(0_usize), &Id::from(2_usize)]
    );
    assert_eq!(model_peers(1, 3), Id::vec_from([0_usize, 2]));
}

#[test]
fn a_model_timer_takes_no_time() {
    assert_eq!(model_timeout(), Duration::ZERO..Duration::ZERO);
}
