// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! An exploration's error written out.

use crate::utils_tests::toy_world::Toy;
use std::error::Error;
use ultrastate_sweep::{explore, Bound, ExploreError};

#[test]
fn each_error_says_what_failed() {
    let toy = Toy {
        bounds: Toy::new(30).bounds.depth(1),
        ..Toy::new(30)
    };
    let bounded = explore(&toy).unwrap_err();
    assert!(
        bounded.to_string().starts_with(
            "the exploration reached the bound of depth 1 with states left unexplored, at the \
             answers [0] (states="
        ),
        "{bounded}"
    );
    assert!(matches!(
        bounded,
        ExploreError::Bounded {
            bound: Bound::Depth(1),
            ..
        }
    ));
    let cases = [
        (
            ExploreError::Broken {
                property: "p",
                answers: vec![1, 0],
            },
            "\"p\" broken; replay with the answers [1, 0]",
        ),
        (
            ExploreError::Collision {
                digest: 0xab,
                first: vec![0],
                second: vec![1],
            },
            "the answers [0] and [1] reach one digest (0xab) but their worlds differ: the \
             digest collides, or leaves out what tells them apart",
        ),
        (
            ExploreError::Nondeterministic {
                answers: vec![2],
                steps: 3,
                reason: "why".to_owned(),
            },
            "the answers [2] over 3 steps did not run as before: why",
        ),
        (
            ExploreError::NeverReached { case: "c" },
            "no run reached the case \"c\"",
        ),
        (
            ExploreError::NoArena { reason: "none" },
            "no arena to keep the world in: none",
        ),
        (
            ExploreError::Misbuilt { reason: "wrong" },
            "the scenario's world is misbuilt: wrong",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
        assert!(error.source().is_none());
    }
}

#[test]
fn a_divergence_says_how_the_lists_were_continued() {
    for (error, text) in [
        (
            ExploreError::Diverged {
                digest: 0xab,
                first: vec![0],
                second: vec![1],
                seed: None,
                at: 2,
            },
            "the answers [0] and [1] reach one digest (0xab) but differ 2 quiet points later \
             when both are continued with every answer 0: the digest leaves out what tells \
             them apart",
        ),
        (
            ExploreError::Diverged {
                digest: 0xab,
                first: vec![0],
                second: vec![1],
                seed: Some(3),
                at: 0,
            },
            "the answers [0] and [1] reach one digest (0xab) but differ 0 quiet points later \
             when both are continued with answers seeded 3: the digest leaves out what tells \
             them apart",
        ),
    ] {
        assert_eq!(error.to_string(), text);
    }
}
