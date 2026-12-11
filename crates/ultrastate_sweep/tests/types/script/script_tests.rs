// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (the chooser's tests of
// `longshore_common`), Apache-2.0.

//! A scripted chooser takes its answers from a list, asks only what has
//! more than one answer, keeps to its budgets, and says where the list ran
//! out.

use ultrastate_sweep::{Asked, Chooser, Decision, Fault, Kind, Script};

const RESET: Fault = Fault::new("reset");
const DELAY: Fault = Fault::new("delay");

fn scripted(answers: &[u16], faults: u32) -> Chooser {
    Chooser::scripted(Script::new(answers, faults))
}

fn script(chooser: &Chooser) -> &Script {
    chooser.script().expect("a scripted chooser")
}

fn asked(chooser: &Chooser) -> Vec<(Asked, u16)> {
    script(chooser)
        .asked()
        .iter()
        .map(|d| (d.asked(), d.answers()))
        .collect()
}

#[test]
fn answers_are_taken_in_order_and_each_decision_recorded() {
    let mut chooser = scripted(&[1, 0, 2, 1], 5);
    assert!(chooser.chance(RESET, 10));
    assert!(!chooser.chance(DELAY, 10));
    assert_eq!(chooser.below(Kind::Pick, 3), 2);
    assert_eq!(chooser.below(Kind::Odds, 8), 1);
    assert_eq!(
        asked(&chooser),
        [
            (Asked::Fault(RESET), 2),
            (Asked::Fault(DELAY), 2),
            (Asked::Draw(Kind::Pick), 3),
            (Asked::Draw(Kind::Odds), 2),
        ]
    );
    let s = script(&chooser);
    assert_eq!(s.used(), 4);
    assert_eq!(
        s.given(),
        [1, 0, 2, 1],
        "one answer for each decision asked"
    );
    assert_eq!(s.faults_left(), 4, "one fault fired");
    assert!(!s.overrun());
    assert_eq!(s.departed(), None);
    // Each decision says what the budgets allowed when it was asked.
    let budgets: Vec<u32> = s.asked().iter().map(|d| d.faults_left()).collect();
    assert_eq!(budgets, [5, 4, 4, 4]);
    assert_eq!(s.asked()[2].orders_left(), None);
}

#[test]
fn a_fault_at_rate_zero_and_a_draw_with_one_outcome_are_not_asked() {
    let mut chooser = scripted(&[], 3);
    assert!(!chooser.chance(RESET, 0));
    assert_eq!(chooser.below(Kind::Pick, 1), 0);
    assert_eq!(chooser.below(Kind::Act, 1), 0);
    assert_eq!(chooser.below(Kind::Size, 1), 0);
    assert_eq!(chooser.below(Kind::Odds, 1), 0);
    let s = script(&chooser);
    assert!(s.asked().is_empty());
    assert_eq!(s.next(), None, "nothing was asked, so nothing ran out");
}

#[test]
fn sizes_try_the_smallest_the_largest_and_the_middle() {
    let answers = |n: u64, count: u16| -> Vec<u64> {
        (0..count)
            .map(|i| scripted(&[i], 0).below(Kind::Size, n))
            .collect()
    };
    assert_eq!(answers(100, 3), [0, 99, 50]);
    assert_eq!(answers(3, 3), [0, 2, 1]);
    assert_eq!(answers(2, 2), [0, 1]);
    let mut chooser = scripted(&[], 0);
    let _: u64 = chooser.below(Kind::Size, 4096);
    assert_eq!(
        script(&chooser).next().map(Decision::answers),
        Some(3),
        "a size has three answers however large"
    );
    let mut two = scripted(&[], 0);
    let _: u64 = two.below(Kind::Size, 2);
    assert_eq!(
        script(&two).next().map(Decision::answers),
        Some(2),
        "a size of two has no middle apart from its ends"
    );
}

#[test]
fn odds_try_zero_and_one() {
    assert_eq!(scripted(&[0], 0).below(Kind::Odds, 8), 0);
    assert_eq!(scripted(&[1], 0).below(Kind::Odds, 8), 1);
}

#[test]
fn a_spent_budget_turns_every_fault_off() {
    let mut chooser = scripted(&[1], 1);
    assert!(chooser.chance(RESET, 10), "the one fault the budget allows");
    assert!(!chooser.chance(RESET, 10), "no budget left: not asked");
    assert!(!chooser.chance(DELAY, 10), "nor any other fault");
    let s = script(&chooser);
    assert_eq!((s.used(), s.faults_left()), (1, 0));
}

#[test]
fn where_the_list_runs_out_is_kept_and_the_rest_answered_zero() {
    let mut chooser = scripted(&[2], 4);
    assert_eq!(chooser.below(Kind::Pick, 3), 2);
    assert_eq!(chooser.below(Kind::Pick, 5), 0, "past the end");
    assert!(!chooser.chance(RESET, 10), "past the end");
    let s = script(&chooser);
    assert!(s.overrun());
    let next = s.next().expect("the first decision past the end");
    assert_eq!((next.asked(), next.answers()), (Asked::Draw(Kind::Pick), 5));
    assert_eq!(s.asked().len(), 1, "nothing past the end is recorded");
    assert_eq!(s.faults_left(), 4, "nothing past the end fires");
}

#[test]
fn an_answer_out_of_range_is_answered_zero_and_kept() {
    let mut chooser = scripted(&[1, 3, 4], 0);
    assert_eq!(chooser.below(Kind::Pick, 3), 1);
    assert_eq!(chooser.below(Kind::Pick, 3), 0, "3 is out of range");
    assert_eq!(chooser.below(Kind::Pick, 3), 0, "and so is 4");
    assert_eq!(script(&chooser).departed(), Some(1), "the first one");
}

#[test]
fn an_order_budget_bounds_departures_from_the_first_order() {
    let mut chooser = Chooser::scripted(Script::new(&[2, 0, 1], 0).orders(2));
    assert_eq!(chooser.below(Kind::Pick, 3), 2, "the first departure");
    assert_eq!(
        chooser.below(Kind::Pick, 3),
        0,
        "the first order spends nothing"
    );
    assert_eq!(chooser.below(Kind::Pick, 3), 1, "the second departure");
    assert_eq!(chooser.below(Kind::Pick, 3), 0, "none left: not asked");
    assert_eq!(chooser.below(Kind::Size, 9), 0, "past the end");
    let s = script(&chooser);
    assert_eq!(s.used(), 3);
    assert_eq!(s.orders_left(), Some(0));
    assert_eq!(
        s.next().map(Decision::asked),
        Some(Asked::Draw(Kind::Size)),
        "a spent order budget asks no pick"
    );
}

#[test]
fn an_act_asks_every_outcome_and_spends_neither_budget() {
    let mut chooser = Chooser::scripted(Script::new(&[2, 1], 0).orders(0));
    assert_eq!(chooser.below(Kind::Act, 3), 2);
    assert_eq!(chooser.below(Kind::Act, 5), 1);
    let s = script(&chooser);
    assert_eq!((s.faults_left(), s.orders_left()), (0, Some(0)));
    assert_eq!(
        asked(&chooser),
        [(Asked::Draw(Kind::Act), 3), (Asked::Draw(Kind::Act), 5)]
    );
}

#[test]
fn a_kind_taken_as_usual_is_not_asked() {
    let mut chooser = Chooser::scripted(
        Script::new(&[1], 0)
            .usual(Kind::Odds)
            .usual(Kind::Size)
            .usual(Kind::Pick)
            .usual(Kind::Act),
    );
    assert_ne!(
        chooser.below(Kind::Odds, 8),
        0,
        "the common side of one in eight"
    );
    assert_eq!(chooser.below(Kind::Odds, 1), 0);
    assert_eq!(chooser.below(Kind::Size, 48), 24, "the middle");
    assert_eq!(chooser.below(Kind::Pick, 48), 0, "the first");
    assert_eq!(chooser.below(Kind::Act, 48), 0, "the first");
    assert!(script(&chooser).asked().is_empty());
    let mut other = Chooser::scripted(Script::new(&[1], 0).usual(Kind::Odds));
    assert_eq!(other.below(Kind::Size, 48), 47, "other kinds are asked");
}

#[test]
#[should_panic(expected = "too many to try each")]
fn a_pick_among_too_many_outcomes_is_refused() {
    let _: u64 = scripted(&[], 0).below(Kind::Pick, 1 << 20);
}

#[test]
fn a_decision_holds_what_it_was_built_with() {
    let decision = Decision::new(Asked::Fault(RESET), 2, 3, Some(1));
    assert_eq!(decision.asked(), Asked::Fault(RESET));
    assert_eq!(
        (
            decision.answers(),
            decision.faults_left(),
            decision.orders_left()
        ),
        (2, 3, Some(1))
    );
    assert_eq!(RESET.name(), "reset");
}
