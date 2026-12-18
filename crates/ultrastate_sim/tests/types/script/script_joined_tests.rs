// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (the chooser's tests of
// `longshore_common`), Apache-2.0; see NOTICE.

//! What the joined chooser adds to the explorer's: faults that cost
//! nothing, waits, a function or a seed that answers past the end of the
//! list, and a list from another run.

use ultrastate_sim::{Asked, Chooser, Decision, Fault, Kind, Script};

const DELAY: Fault = Fault::new("Delay");
const RESET: Fault = Fault::new("Reset");

fn script(chooser: &Chooser) -> &Script {
    chooser.script().expect("a scripted chooser")
}

#[test]
fn a_fault_made_free_fires_whatever_the_budget() {
    let mut chooser = Chooser::scripted(Script::new(&[1, 1, 1, 1], 1).free(DELAY));
    assert!(chooser.chance(DELAY, 10), "free");
    assert!(chooser.chance(RESET, 10), "spends the one fault");
    assert!(chooser.chance(DELAY, 10), "delay stays free");
    assert!(!chooser.chance(RESET, 10), "the budget is spent: not asked");
    let s = script(&chooser);
    assert_eq!((s.used(), s.faults_left()), (3, 0));
    assert_eq!(s.free_set(), [DELAY]);
}

#[test]
fn the_free_faults_are_a_set_ordered_by_name() {
    let a = Script::new(&[], 0).free(RESET).free(DELAY).free(RESET);
    let b = Script::new(&[], 0).free(DELAY).free(RESET);
    assert_eq!(a.free_set(), [DELAY, RESET]);
    assert_eq!(a, b);
    assert!(Chooser::scripted(a.clone()).same(&Chooser::scripted(b)));
    let c = Script::new(&[], 0).free(DELAY);
    assert!(!Chooser::scripted(a).same(&Chooser::scripted(c)));
}

#[test]
fn a_wait_is_tried_as_a_size_is() {
    let answers: Vec<u64> = (0..3)
        .map(|i| Chooser::scripted(Script::new(&[i], 0)).below(Kind::Wait, 100))
        .collect();
    assert_eq!(answers, [0, 99, 50]);
    let mut usual = Chooser::scripted(Script::new(&[1], 0).usual(Kind::Wait));
    assert_eq!(usual.below(Kind::Wait, 48), 24, "the middle");
    assert_eq!(usual.below(Kind::Size, 48), 47, "a size is still asked");
    assert_eq!(usual.below(Kind::Wait, 1), 0);
    assert_eq!(Kind::Wait.bit(), 16);
}

/// Answers a decision with its last answer, and a fault with its budget
/// left as the answer when it has one.
fn last(decision: Decision, script: &Script) -> u16 {
    match decision.asked() {
        Asked::Fault(_) => u16::from(script.faults_left() > 0),
        Asked::Draw(_) => decision.answers() - 1,
    }
}

#[test]
fn past_the_end_a_branching_script_asks_its_function_and_records_both() {
    let mut chooser = Chooser::scripted(Script::new(&[0], 1).branching(last));
    assert_eq!(chooser.below(Kind::Pick, 3), 0, "from the list");
    assert_eq!(chooser.below(Kind::Pick, 5), 4, "from the function");
    assert!(chooser.chance(RESET, 10), "one fault left");
    assert!(!chooser.chance(RESET, 10), "none left: not asked");
    let s = script(&chooser);
    assert!(!s.overrun());
    assert_eq!(s.given(), [0, 4, 1]);
    assert_eq!(s.asked().len(), 3);
    assert_eq!(s.past(), 0, "a branch is not the seed");
}

#[test]
fn room_reserved_holds_the_decisions_recorded_in_place() {
    let mut chooser = Chooser::scripted(Script::new(&[], 0).branching(|_, _| 0));
    let first = |c: &Chooser| (script(c).asked().as_ptr(), script(c).given().as_ptr());
    let _: u64 = chooser.below(Kind::Pick, 2);
    if let Some(s) = chooser.script_mut() {
        s.queue(&[1]);
        s.reserve(64);
    }
    let at = first(&chooser);
    for _ in 0..64 {
        let _: u64 = chooser.below(Kind::Pick, 2);
    }
    assert_eq!(first(&chooser), at, "recorded where they were");
    let s = script(&chooser);
    assert_eq!((s.asked().len(), s.given()[..2].to_vec()), (65, vec![0, 1]));
}

#[test]
fn an_answer_of_the_function_out_of_range_is_a_departure() {
    let mut chooser = Chooser::scripted(Script::new(&[], 0).branching(|_, _| 9));
    assert_eq!(chooser.below(Kind::Pick, 3), 0);
    assert_eq!(script(&chooser).departed(), Some(0));
}

#[test]
fn past_the_end_a_seeded_script_answers_on_in_range_and_alike() {
    for seed in 0..50 {
        let run = |from: u64| {
            let mut chooser = Chooser::scripted(Script::new(&[1], 4).beyond(from));
            let first = chooser.below(Kind::Pick, 2);
            let rest: Vec<u64> = (0..20).map(|_| chooser.below(Kind::Pick, 7)).collect();
            let fired = (0..20).filter(|_| chooser.chance(RESET, 10)).count();
            (first, rest, fired, chooser)
        };
        let (first, rest, fired, chooser) = run(seed);
        assert_eq!(first, 1, "the list first");
        assert!(rest.iter().all(|&a| a < 7));
        assert!(fired <= 4, "the budget holds past the end");
        let s = script(&chooser);
        assert_eq!((s.used(), s.asked().len()), (1, 1), "nothing recorded");
        assert!(!s.overrun());
        assert!(
            (20..=40).contains(&s.past()),
            "each pick and each fault asked"
        );
        let again = run(seed);
        assert_eq!((again.0, again.1, again.2), (first, rest, fired));
    }
    let a: Vec<u64> = {
        let mut c = Chooser::scripted(Script::new(&[], 0).beyond(1));
        (0..32).map(|_| c.below(Kind::Act, 1000)).collect()
    };
    let b: Vec<u64> = {
        let mut c = Chooser::scripted(Script::new(&[], 0).beyond(2));
        (0..32).map(|_| c.below(Kind::Act, 1000)).collect()
    };
    assert_ne!(a, b, "another seed, other answers");
}

#[test]
fn a_spent_budget_asks_nothing_past_the_end_either() {
    let mut chooser = Chooser::scripted(Script::new(&[], 0).beyond(3));
    assert!(!chooser.chance(RESET, 1_000_000));
    assert_eq!(script(&chooser).past(), 0);
}

#[test]
fn a_branch_answers_before_a_seed() {
    let mut chooser = Chooser::scripted(Script::new(&[], 0).beyond(3).branching(last));
    assert_eq!(chooser.below(Kind::Act, 6), 5);
    assert_eq!(script(&chooser).past(), 0);
    assert_eq!(script(&chooser).given(), [5]);
}

#[test]
fn a_list_from_another_run_says_where_it_departed() {
    // A list made where the third decision had five answers, given to a run
    // where it has three: the run departs at its third answer.
    let mut chooser = Chooser::scripted(Script::new(&[1, 0, 4, 2], 0));
    assert_eq!(chooser.below(Kind::Act, 2), 1);
    assert_eq!(chooser.below(Kind::Act, 2), 0);
    assert_eq!(chooser.below(Kind::Act, 3), 0, "4 is out of range");
    assert_eq!(chooser.below(Kind::Act, 3), 2, "later answers still count");
    assert_eq!(script(&chooser).departed(), Some(2));
}

#[test]
fn queued_answers_replace_those_not_yet_used() {
    let mut chooser = Chooser::scripted(Script::new(&[1, 1, 1], 0));
    assert_eq!(chooser.below(Kind::Act, 3), 1);
    chooser
        .script_mut()
        .expect("a scripted chooser")
        .queue(&[2, 0]);
    assert_eq!(chooser.below(Kind::Act, 3), 2);
    assert_eq!(chooser.below(Kind::Act, 3), 0);
    assert_eq!(chooser.below(Kind::Act, 3), 0, "past the end");
    assert!(script(&chooser).overrun());
    assert!(Chooser::seeded(1).script_mut().is_none());
}

#[test]
fn scripts_compare_by_every_field_and_by_whether_they_branch() {
    let base = || Script::new(&[1, 2], 3);
    assert_eq!(base(), base());
    assert_ne!(base(), Script::new(&[1], 3));
    assert_ne!(base(), base().orders(1));
    assert_ne!(base(), base().usual(Kind::Size));
    assert_eq!(
        base().usual_bits(Kind::Size.bit()),
        base().usual(Kind::Size)
    );
    assert_ne!(base(), base().free(RESET));
    assert_ne!(base(), base().beyond(1));
    assert_ne!(base(), base().branching(last));
    assert_eq!(base().branching(last), base().branching(|_, _| 0));
    let mut used = Chooser::scripted(base());
    let _: u64 = used.below(Kind::Act, 3);
    assert_ne!(used, Chooser::scripted(base()), "a place in the list");
    let mut past = Chooser::scripted(Script::new(&[], 0).beyond(1));
    let _: u64 = past.below(Kind::Act, 3);
    assert_ne!(past, Chooser::scripted(Script::new(&[], 0).beyond(1)));
}
