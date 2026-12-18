// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (its explorer's tests), Apache-2.0.

//! The walk over one world: every answer to every decision tried, states
//! merged, properties judged, counts reported; in the arena, by clone and
//! by replay alike.

use crate::utils_tests::bits_world::Bits;
use crate::utils_tests::chores_world::Chores;
use crate::utils_tests::graph_world::{Graph, Node, Node::*};
use crate::utils_tests::ledger_world::Ledger;
use crate::utils_tests::steady_world::Steady;
use crate::utils_tests::toy_world::Toy;
use ultrastate_sweep::{
    explore, explore_cloned, explore_replayed, replay, ExploreError, ExploreReport, Kept, Kind,
    NO_CYCLE, PANICKED, SETTLED,
};

/// Every count of `report`, in the order the report shows them.
pub fn counts(report: &ExploreReport) -> [usize; 9] {
    [
        report.states(),
        report.events(),
        report.tried(),
        report.steps(),
        report.rerun(),
        report.copies(),
        report.audits(),
        report.answers(),
        report.depth(),
    ]
}

#[test]
fn a_tree_of_two_rounds_is_counted_as_by_hand() {
    // Three decisions of two answers (the root's, and one after each first
    // bit) and four ends: 7 states, 6 events, each tried; a step for each
    // answer; the two quiet points after the first round have no copy when
    // reached, and are brought back from the root's by running one step
    // again each, which copies them.
    let report = explore(&Bits::new(2)).unwrap();
    assert_eq!(counts(&report), [7, 6, 6, 6, 2, 3, 0, 2, 2]);
    assert_eq!(report.kept(), Kept::InArena);
    let cloned = explore_cloned(&Bits::new(2)).unwrap();
    assert_eq!(counts(&cloned), counts(&report));
    assert_eq!(cloned.kept(), Kept::ByClone);
    let replayed = explore_replayed(&Bits::new(2)).unwrap();
    assert_eq!(counts(&replayed), counts(&report));
    assert_eq!(replayed.kept(), Kept::ByReplay);
}

#[test]
fn a_tree_of_three_rounds_is_counted_as_by_hand() {
    // Seven decisions and eight ends: 15 states, 14 events, each tried and
    // each a step. Each quiet point of the second round with no copy, and
    // that of the first round before it, is brought back by running steps
    // again: from the start's copy to the first round's quiet point (one
    // step), then from that copy to the second round's (one step), for
    // each of the two first-round quiet points; and the second of each
    // pair of second-round quiet points from the start (two steps each). 8
    // steps run again, and 7 copies, the start's among them.
    let report = explore(&Bits::new(3)).unwrap();
    assert_eq!(counts(&report), [15, 14, 14, 14, 8, 7, 0, 3, 3]);
    assert_eq!(
        counts(&explore_cloned(&Bits::new(3)).unwrap()),
        counts(&report)
    );
    assert_eq!(
        counts(&explore_replayed(&Bits::new(3)).unwrap()),
        counts(&report)
    );
}

#[test]
fn runs_that_meet_are_merged_and_each_first_merge_audited() {
    // The sum of three bits: decisions at sums {0}, {0, 1}, {0, 1, 2} and
    // ends at sums 0 to 3, 10 states; the second list to reach (2, 1),
    // (3, 1) and (3, 2) is each audited once.
    let bits = Bits {
        merging: true,
        ..Bits::new(3)
    };
    let report = explore(&bits).unwrap();
    let [states, events, tried, _, _, _, audits, answers, depth] = counts(&report);
    assert_eq!((states, events, tried, audits), (10, 12, 12, 3));
    assert_eq!((answers, depth), (3, 3));
    assert_eq!(counts(&explore_cloned(&bits).unwrap()), counts(&report));
    assert_eq!(counts(&explore_replayed(&bits).unwrap()), counts(&report));
}

#[test]
fn a_toy_within_its_bounds_is_covered_and_its_states_merged() {
    let report = explore(&Toy::new(30)).unwrap();
    // Without merging, the lists of answers number in the millions; merged
    // by digest, the states are about the values times the parities, and
    // the answers given in the step before.
    assert!(report.states() < 300, "{report}");
    assert!(report.answers() >= 10, "{report}");
    assert_eq!(report.tried(), report.events(), "{report}");
    assert!(report.audits() > 0, "{report}");
    assert_eq!(
        counts(&explore_cloned(&Toy::new(30)).unwrap()),
        counts(&report)
    );
    assert_eq!(
        counts(&explore_replayed(&Toy::new(30)).unwrap()),
        counts(&report)
    );
}

#[test]
fn a_broken_invariant_fails_with_the_shortest_list_that_breaks_it() {
    let toy = Toy {
        never: Some(6),
        ..Toy::new(30)
    };
    let Err(ExploreError::Broken { property, answers }) = explore(&toy) else {
        panic!("not broken");
    };
    assert_eq!(property, "the count is never the forbidden value");
    assert_eq!(answers, [2, 2], "6 is 3 + 3");
    assert_eq!(
        replay(&toy, &answers).broken(),
        [property],
        "a run stopped by a broken invariant is not also an unsettled end"
    );
}

#[test]
fn a_run_stuck_at_its_end_fails_as_unsettled() {
    let toy = Toy {
        stuck: true,
        ..Toy::new(5)
    };
    let Err(ExploreError::Broken { property, answers }) = explore(&toy) else {
        panic!("not broken");
    };
    assert_eq!(property, SETTLED);
    assert_eq!(replay(&toy, &answers).broken(), [SETTLED]);
}

#[test]
fn coming_back_to_a_quiet_point_passed_is_a_cycle() {
    let toy = Toy {
        wraps: true,
        ..Toy::new(5)
    };
    let Err(ExploreError::Broken { property, answers }) = explore_cloned(&toy) else {
        panic!("not broken");
    };
    assert_eq!(property, NO_CYCLE);
    assert_eq!(replay(&toy, &answers).broken(), [NO_CYCLE]);
}

#[test]
fn a_last_step_that_ends_the_run_without_changing_anything_is_no_cycle() {
    // Two helpers, each doing two chores: the act the first step asks, and
    // for each answer the end that the third step reaches unchanged.
    let chores = Chores {
        helpers: 2,
        ..Chores::new(2)
    };
    let report = explore(&chores).unwrap();
    let [states, _, _, steps, _, _, _, _, depth] = counts(&report);
    assert_eq!((states, steps, depth), (3, 6, 3), "{report}");
    assert_eq!(counts(&explore_cloned(&chores).unwrap()), counts(&report));
    assert_eq!(counts(&explore_replayed(&chores).unwrap()), counts(&report));
}

#[test]
fn a_run_that_ends_unchanged_and_unsettled_breaks_settled_not_no_cycle() {
    let chores = Chores {
        settles: false,
        ..Chores::new(2)
    };
    for explored in [
        explore(&chores),
        explore_cloned(&chores),
        explore_replayed(&chores),
    ] {
        let Err(ExploreError::Broken { property, answers }) = explored else {
            panic!("not broken");
        };
        assert_eq!((property, answers.as_slice()), (SETTLED, &[][..]));
    }
}

#[test]
fn a_step_going_on_without_changing_anything_is_a_cycle() {
    let chores = Chores {
        ends: false,
        ..Chores::new(2)
    };
    for explored in [
        explore(&chores),
        explore_cloned(&chores),
        explore_replayed(&chores),
    ] {
        let Err(ExploreError::Broken { property, answers }) = explored else {
            panic!("not broken");
        };
        assert_eq!((property, answers.as_slice()), (NO_CYCLE, &[][..]));
    }
}

#[test]
fn with_repeats_allowed_coming_back_to_a_quiet_point_is_a_merge() {
    let toy = Toy {
        wraps: true,
        bounds: Toy::new(5).bounds.repeats_allowed().depth(40),
        ..Toy::new(5)
    };
    let report = explore(&toy).unwrap();
    assert!(report.states() <= 30, "{report}");
}

#[test]
fn a_step_that_panics_fails_with_the_list_that_makes_it_panic() {
    let toy = Toy {
        panics_at: Some(4),
        ..Toy::new(30)
    };
    let Err(ExploreError::Broken { property, answers }) = explore(&toy) else {
        panic!("not broken");
    };
    assert_eq!(property, PANICKED);
    let replayed = replay(&toy, &answers);
    assert_eq!(replayed.broken(), [PANICKED]);
    assert_eq!(replayed.panic(), Some("the count reached 4"));
    assert!(answers.len() <= 2, "{answers:?}");
}

#[test]
fn a_case_no_run_reaches_fails() {
    let toy = Toy {
        unreachable_case: true,
        ..Toy::new(30)
    };
    assert_eq!(
        explore(&toy).unwrap_err(),
        ExploreError::NeverReached {
            case: "the count is 1000"
        }
    );
}

#[test]
fn a_list_that_breaks_nothing_replays_clean() {
    let replayed = replay(&Toy::new(30), &[0, 1, 2]);
    assert!(replayed.broken().is_empty());
    assert!(!replayed.is_cut());
}

#[test]
fn an_order_budget_bounds_the_departures_from_the_first_pick() {
    let bounded = |orders| {
        let toy = Toy {
            bounds: Toy::new(30).bounds.orders(orders),
            ..Toy::new(30)
        };
        explore(&toy).unwrap()
    };
    let (none, one) = (bounded(0), bounded(1));
    let all = explore(&Toy::new(30)).unwrap();
    // With no departure the toy only ever adds 1: nothing is left to
    // decide, and its one run ends in its one state.
    assert_eq!((none.states(), none.answers()), (1, 0), "{none}");
    assert!(
        none.states() < one.states() && one.states() < all.states(),
        "{none}; {one}; {all}"
    );
    assert!(none.to_string().contains("orders=0"), "{none}");
}

#[test]
fn a_kind_taken_as_usual_is_not_explored() {
    let usual = Toy {
        bounds: Toy::new(5).bounds.usual(Kind::Pick),
        ..Toy::new(5)
    };
    let (all, one) = (explore(&Toy::new(5)).unwrap(), explore(&usual).unwrap());
    assert!(all.states() > one.states(), "{all} against {one}");
    assert_eq!(one.states(), 1, "{one}");
}

#[test]
fn faults_fire_within_their_budget_and_widen_the_space() {
    let within = |faults| {
        let toy = Toy {
            leaps: true,
            bounds: Toy::new(12).bounds.faults(faults),
            ..Toy::new(12)
        };
        // "no more leaps than the fault budget" would break otherwise.
        explore(&toy).unwrap()
    };
    let (none, one, two) = (within(0), within(1), within(2));
    assert!(
        none.states() < one.states() && one.states() < two.states(),
        "{none}; {one}; {two}"
    );
    assert_eq!(none.states(), explore(&Toy::new(12)).unwrap().states());
    assert!(two.to_string().contains("faults=2"), "{two}");
}

#[test]
fn a_report_names_its_counts_and_bounds() {
    let report = explore(&Bits::new(2)).unwrap();
    assert_eq!(report.bounds(), ultrastate_sweep::Bounds::new());
    assert!(report.elapsed().as_secs() < 60);
    assert_eq!(
        report.to_string(),
        "states=7, events=6, tried=6, steps=6, rerun=2, copies=3, audits=0, recorded=0, \
         answers=2, depth=2, sec=0; within faults=2, orders=any, depth=1000, states=10000000, sec=60; \
         kept in the arena"
    );
    assert!(explore_cloned(&Bits::new(2))
        .unwrap()
        .to_string()
        .ends_with("kept by clone"));
    assert!(explore_replayed(&Bits::new(2))
        .unwrap()
        .to_string()
        .ends_with("kept by replay"));
}

#[test]
fn a_world_that_allocates_as_it_steps_is_put_back_whole() {
    // Each step grows a map, a log and their strings in the arena; every
    // copy put back must hold them as they were, which the invariant reads
    // back from the log. The log is history, left out of the digest, so
    // runs that deposit alike merge.
    let ledger = Ledger {
        rounds: 4,
        credits_twice: false,
    };
    let report = explore(&ledger).unwrap();
    assert_eq!(report.tried(), report.events(), "{report}");
    assert!(report.copies() > 1 && report.audits() > 0, "{report}");
    assert!(report.states() < 9_usize.pow(4), "{report}");
    assert_eq!(counts(&explore_cloned(&ledger).unwrap()), counts(&report));
    assert_eq!(counts(&explore_replayed(&ledger).unwrap()), counts(&report));
}

#[test]
fn a_ledger_that_credits_twice_fails_with_the_shortest_list_that_does() {
    let ledger = Ledger {
        rounds: 4,
        credits_twice: true,
    };
    for found in [
        explore(&ledger),
        explore_cloned(&ledger),
        explore_replayed(&ledger),
    ] {
        let Err(ExploreError::Broken { property, answers }) = found else {
            panic!("not broken: {found:?}");
        };
        assert_eq!(property, "the balances hold what the log deposited");
        // Two deposits of the smallest amount into the first account: each
        // round picks an account, then sizes the amount.
        assert_eq!(answers, [0, 0, 0, 0]);
        assert_eq!(replay(&ledger, &answers).broken(), [property]);
    }
    assert!(replay(&ledger, &[0, 0, 1, 0]).broken().is_empty());
}

/// From the start (0), three routes reach node 4: through 1 and 2 in three
/// steps, through 3 in two, and through 5 in two. Node 4 asks for one of two
/// ends.
const THREE_ROUTES: &[Node] = &[
    Ask(&[1, 3, 5]),
    Then(2),
    Then(4),
    Then(4),
    Ask(&[6, 7]),
    Then(4),
    End,
    End,
];

#[test]
fn a_state_reached_again_with_more_steps_left_is_expanded_again() {
    // Four states: the start's decision, node 4's, and the two ends. The
    // first route reaches node 4 in three steps; the second in two, with a
    // step more left, so its decision is expanded again: 3 + 2 + 2 events,
    // each tried. The third reaches it with as many steps left as the
    // second, and merges. Steps: 4 and 1, 3 and 1, and 2 then the one that
    // finds the merge; run again: 3 and 2 to bring node 4 back; copies: the
    // start's and node 4's twice. Each quiet point reached by a second list
    // is audited once: node 4 and the two ends; the third list to reach node
    // 4 is not audited again.
    let graph = Graph::new(THREE_ROUTES);
    let report = explore(&graph).unwrap();
    assert_eq!(counts(&report), [4, 7, 7, 12, 5, 3, 3, 2, 4]);
    assert_eq!(counts(&explore_cloned(&graph).unwrap()), counts(&report));
    assert_eq!(counts(&explore_replayed(&graph).unwrap()), counts(&report));
}

#[test]
fn a_world_on_the_heap_records_its_decisions_without_allocating_in_a_step() {
    // Each step asks a decision the chooser records; on the heap, room for
    // it is made before the step, as a world whose steps must not allocate
    // needs. Forty rounds pass every doubling of the room up to 64.
    let steady = Steady { rounds: 40 };
    for explored in [explore_cloned(&steady), explore_replayed(&steady)] {
        let report = explored.unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(report.answers(), 40, "{report}");
    }
}
