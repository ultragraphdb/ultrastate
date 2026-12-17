// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The errors that an exploration must refuse, held to the crate's lines of
//! `conformance/refused/checks.txt`.

use crate::traits::expansion_observer_tests as observer;
use crate::types::checker::checker_tests as checker;
use crate::types::path::path_replay_tests as replay;
use crate::utils::{sweep_exhaustive_tests as bounds, sweep_tests as sweep};
use crate::utils_tests::refused_errors::{assert_listed_and_refused, Planted};

/// Each error a check must refuse, with the test that plants it.
const PLANTED: &[Planted] = &[
    (
        "the exploration",
        "a reachable state that violates a property required of every state",
        checker::discoveries_are_named_and_classified,
    ),
    (
        "the exploration",
        "a run that its bound on the states ends",
        bounds::the_state_bound_ends_a_run_naming_it,
    ),
    (
        "the exploration",
        "a run that shows its observer only some of the states",
        observer::a_run_that_shows_its_observer_only_some_of_the_states_fails,
    ),
    (
        "the exploration",
        "a panic in the model",
        checker::a_panic_in_the_model_fails_the_outcome,
    ),
    (
        "the exploration",
        "a panic on one of several threads",
        sweep::a_panic_on_a_thread_that_shares_the_frontier_ends_the_run,
    ),
    (
        "the exploration",
        "a violation whose recorded path starts at no initial state",
        checker::a_path_that_does_not_replay_fails_the_outcome,
    ),
    (
        "the exploration",
        "a violation whose recorded path leads to another state",
        replay::a_discovery_that_replays_to_another_state_fails_the_run,
    ),
];

#[test]
fn every_listed_error_is_planted_and_refused() {
    assert_listed_and_refused(PLANTED);
}
