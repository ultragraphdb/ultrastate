// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The covering search held to a full exploration, on models with random rules.

use crate::utils_tests::post::{Flaw, Post, Sent};
use std::collections::HashSet;
use ultrastate_sweep::{Covering, CoveringSearch, Model};

const SEEDS: std::ops::Range<u64> = 0..300;

/// Every reachable state, found without the crate's explorers.
fn reachable(model: &Post) -> HashSet<Sent> {
    let mut found: HashSet<Sent> = model.init_states().into_iter().collect();
    let mut left: Vec<Sent> = found.iter().copied().collect();
    while let Some(state) = left.pop() {
        for next in model.next_states(&state) {
            if found.insert(next) {
                left.push(next);
            }
        }
    }
    found
}

/// How the search of the model of `seed` differs from the full exploration.
fn differences(seed: u64, flaw: Flaw) -> Vec<String> {
    let model = Post::new(seed, flaw);
    let states = reachable(&model);
    let report = CoveringSearch::new(Post::new(seed, flaw)).run().unwrap();
    // The order that the condition speaks of, whatever the model claims.
    let covers = |b: &Sent, a: &Sent| {
        (b.level, b.passed) == (a.level, a.passed) && a.messages & !b.messages == 0
    };
    let mut found = Vec::new();
    for state in &states {
        if !report.kept().iter().any(|kept| covers(kept, state)) {
            found.push(format!("{state:?} is reachable and not covered"));
        }
    }
    for kept in report.kept() {
        if !states.contains(kept) {
            found.push(format!("{kept:?} is kept and not reachable"));
        }
    }
    for property in model.properties() {
        let holds = states.iter().all(|state| property.holds(&model, state));
        let violated = (report.violations().iter()).any(|(name, _)| *name == property.name());
        if violated && holds {
            found.push(format!(
                "{} holds, and is reported violated",
                property.name()
            ));
        }
        if report.covered().contains(&property.name()) && !holds {
            found.push(format!(
                "{} is violated, and reported covered",
                property.name()
            ));
        }
    }
    found
}

/// The differences over all seeds.
fn over_all_seeds(flaw: Flaw) -> Vec<String> {
    SEEDS.flat_map(|seed| differences(seed, flaw)).collect()
}

#[test]
fn the_search_agrees_with_a_full_exploration() {
    assert_eq!(over_all_seeds(Flaw::None), Vec::<String>::new());
}

#[test]
fn kept_states_do_not_cover_each_other_and_covered_ones_are_left_out() {
    let (mut kept, mut full) = (0, 0);
    for seed in SEEDS {
        let model = Post::new(seed, Flaw::None);
        let report = CoveringSearch::new(Post::new(seed, Flaw::None))
            .run()
            .unwrap();
        for (i, a) in report.kept().iter().enumerate() {
            for (j, b) in report.kept().iter().enumerate() {
                let covered = model.control(a) == model.control(b) && model.covers(a, b);
                assert!(i == j || !covered, "seed {seed}: {a:?} covers {b:?}");
            }
        }
        kept += report.kept().len();
        full += reachable(&model).len();
    }
    assert!(kept * 2 < full, "{kept} states kept of {full}");
}

#[test]
fn a_rank_saves_work_and_changes_no_state_kept() {
    let (mut with, mut without) = (0, 0);
    for seed in SEEDS {
        let ranked = CoveringSearch::new(Post::new(seed, Flaw::None))
            .run()
            .unwrap();
        let model = Post {
            ranked: false,
            ..Post::new(seed, Flaw::None)
        };
        let unranked = CoveringSearch::new(model).run().unwrap();
        let kept = |states: &[Sent]| states.iter().copied().collect::<HashSet<_>>();
        assert_eq!(kept(ranked.kept()), kept(unranked.kept()), "seed {seed}");
        with += ranked.expanded();
        without += unranked.expanded();
    }
    assert!(
        with < without,
        "{with} states expanded with a rank, {without} without"
    );
}

#[test]
fn each_broken_condition_is_seen_by_the_comparison() {
    let seen = |flaw, text: &str| over_all_seeds(flaw).iter().any(|d| d.contains(text));
    assert!(seen(Flaw::StepReadsTheMessages, "not covered"));
    assert!(seen(Flaw::OrderIgnoresTheMessages, "not covered"));
    assert!(seen(Flaw::ControlLeavesOutTheHistory, "not covered"));
    assert!(seen(
        Flaw::PreservedIsWrong,
        "is violated, and reported covered"
    ));
}

#[test]
fn a_path_leads_to_each_violation() {
    let mut paths = 0;
    for seed in SEEDS {
        let model = Post::new(seed, Flaw::None);
        let report = CoveringSearch::new(Post::new(seed, Flaw::None))
            .run()
            .unwrap();
        for (name, path) in report.violations() {
            let property = model.property(name).unwrap();
            assert!(
                !property.holds(&model, path.last_state()),
                "seed {seed}: {name}"
            );
            let mut state = model.init_states()[0];
            for (left, action) in path.steps() {
                assert_eq!(*left, state);
                state = model.next_state(left, *action).unwrap();
            }
            assert_eq!(state, *path.last_state());
            paths += 1;
        }
    }
    assert!(paths > 100, "{paths} violations");
}
