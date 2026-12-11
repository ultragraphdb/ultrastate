// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A list of answers replayed as an ordinary test: a scripted chooser
//! reproduces a run, and a failing list replays to its failure.

use crate::utils_tests::bits_world::{Bits, Panic};
use crate::utils_tests::chores_world::Chores;
use crate::utils_tests::graph_world::{Graph, Node::*};
use crate::utils_tests::toy_world::Toy;
use ultrastate_sweep::{
    explore, replay, Asked, Chooser, ExploreError, Kind, Scenario, Script, Stepped, NO_CYCLE,
    SETTLED,
};

/// The counts a toy's world goes through when its chooser is `chooser`,
/// for `steps` steps.
fn counts_of(toy: &Toy, chooser: Chooser, steps: usize) -> Vec<u32> {
    let mut world = toy.build(chooser);
    (0..steps)
        .map(|_| {
            let _: Stepped = toy.step(&mut world);
            world.value
        })
        .collect()
}

#[test]
fn a_scripted_chooser_reproduces_a_run() {
    let toy = Toy::new(30);
    let script = || Chooser::scripted(Script::new(&[2, 0, 1], 0));
    assert_eq!(counts_of(&toy, script(), 3), [3, 4, 6]);
    assert_eq!(counts_of(&toy, script(), 3), counts_of(&toy, script(), 3));
    let replayed = replay(&toy, &[2, 0, 1]);
    assert_eq!((replayed.steps(), replayed.used()), (3, 3));
    let next = replayed.next().unwrap();
    assert_eq!((next.asked(), next.answers()), (Asked::Draw(Kind::Pick), 3));
    assert!(replayed.broken().is_empty());
    assert_eq!((replayed.panic(), replayed.mismatch()), (None, None));
}

#[test]
fn a_seeded_chooser_reproduces_a_run() {
    let toy = Toy::new(1_000);
    let seeded = |seed| counts_of(&toy, Chooser::seeded(seed), 50);
    assert_eq!(seeded(9), seeded(9));
    assert_ne!(seeded(9), seeded(10));
}

#[test]
fn a_failing_lists_shortest_answers_replay_to_the_same_failure() {
    for never in [5, 7, 11] {
        let toy = Toy {
            never: Some(never),
            ..Toy::new(30)
        };
        let Err(ExploreError::Broken { property, answers }) = explore(&toy) else {
            panic!("{never} not found");
        };
        assert_eq!(replay(&toy, &answers).broken(), [property]);
        // No shorter list reaches the forbidden count: each step adds at
        // most 3.
        assert_eq!(answers.len(), never.div_ceil(3) as usize, "{answers:?}");
        let counts = counts_of(
            &toy,
            Chooser::scripted(Script::new(&answers, 0)),
            answers.len(),
        );
        assert_eq!(counts.last(), Some(&never), "{answers:?}");
    }
}

#[test]
fn an_answer_out_of_range_is_a_mismatch() {
    let replayed = replay(&Toy::new(30), &[1, 3]);
    assert_eq!(
        replayed.mismatch(),
        Some("answer 1 is out of range for its decision")
    );
    assert!(replayed.broken().is_empty());
}

#[test]
fn a_panic_replays_with_its_message() {
    let with = |panics| {
        let bits = Bits {
            panics,
            ..Bits::new(3)
        };
        replay(&bits, &[0, 0]).panic().map(str::to_owned)
    };
    assert_eq!(with(Panic::Text).as_deref(), Some("the second round"));
    assert_eq!(
        with(Panic::Value).as_deref(),
        Some("a panic without a message")
    );
    assert_eq!(with(Panic::Not), None);
}

#[test]
fn a_world_broken_as_built_replays_broken_with_no_answer() {
    let graph = Graph {
        broken: &[0],
        ..Graph::new(&[Then(1), End])
    };
    let replayed = replay(&graph, &[]);
    assert_eq!(
        replayed.broken(),
        ["the walk never stands on a broken node"]
    );
    assert_eq!((replayed.steps(), replayed.next()), (0, None));
    let Err(ExploreError::Broken { answers, .. }) = explore(&graph) else {
        panic!("not broken");
    };
    assert!(answers.is_empty());
}

#[test]
fn a_replay_stops_where_an_invariant_breaks() {
    // 2 is the count after the answer 1 (adding 2); the run stops there,
    // asking nothing more.
    let toy = Toy {
        never: Some(2),
        ..Toy::new(30)
    };
    let replayed = replay(&toy, &[1]);
    assert_eq!(
        replayed.broken(),
        ["the count is never the forbidden value"]
    );
    assert_eq!((replayed.steps(), replayed.used()), (1, 1));
    assert_eq!(replayed.next(), None);
}

#[test]
fn a_replay_ends_at_a_last_step_that_changes_nothing() {
    // Two chores done, then a step that finds none left: three steps, the
    // last ending the run at the quiet point it started from.
    let replayed = replay(&Chores::new(2), &[]);
    assert!(replayed.broken().is_empty(), "{:?}", replayed.broken());
    assert_eq!((replayed.steps(), replayed.next()), (3, None));
    let unsettled = Chores {
        settles: false,
        ..Chores::new(2)
    };
    assert_eq!(replay(&unsettled, &[]).broken(), [SETTLED]);
    let going = Chores {
        ends: false,
        ..Chores::new(2)
    };
    assert_eq!(replay(&going, &[]).broken(), [NO_CYCLE]);
}
