// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Graph::checked`: the limits, refusals at run time, and refusals of random graphs.

use crate::utils_tests::charts::deep::{Deep, Depth, Ev, Sig, State, GRAPH};
use crate::utils_tests::random::{self, ROWS};
use hegel::{generators as gs, TestCase};
use std::cell::Cell;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Once;
use ultrastate_statechart::{Graph, Kind, Memory, Outcome, Row, LEVELS_MOST, NO_ROW};

#[test]
fn sixteen_states_one_in_another_are_entered_and_left_whole() {
    let mut cx = Depth::default();
    let mut m = Deep::start(&mut cx);
    assert_eq!((m.leaf(), cx.active, cx.entered), (State::l15, 16, 16));
    // To the outermost, fifteen levels above: the fifteen below it are
    // left, and entered again by their initial transitions.
    assert!(m.dispatch(&mut cx, &Ev(Sig::A)).is_some());
    assert_eq!((m.leaf(), cx.active, cx.entered), (State::l15, 16, 31));
    // Out of all sixteen, and back through a deep history to the leaf.
    assert_eq!(
        m.dispatch(&mut cx, &Ev(Sig::C)),
        Some(GRAPH.find("l00", "C", &[]))
    );
    assert_eq!((m.leaf(), cx.active), (State::out, 0));
    assert_eq!(
        m.dispatch(&mut cx, &Ev(Sig::C)),
        Some(GRAPH.find("out", "C", &[]))
    );
    assert_eq!((m.leaf(), cx.active, cx.entered), (State::l15, 16, 47));
    // Out again, and straight to the deepest state: the sixteen states on
    // the way are entered by one transition, none left out.
    assert!(m.dispatch(&mut cx, &Ev(Sig::C)).is_some());
    assert_eq!((m.leaf(), cx.active), (State::out, 0));
    assert_eq!(
        m.dispatch(&mut cx, &Ev(Sig::D)),
        Some(GRAPH.find("out", "D", &[]))
    );
    assert_eq!((m.leaf(), cx.active, cx.entered), (State::l15, 16, 63));
}

#[test]
fn a_branch_fifteen_choices_deep_is_taken_and_labelled_by_its_whole_path() {
    let mut cx = Depth::default();
    let mut m = Deep::start(&mut cx);
    let innermost = GRAPH.find("l15", "B", &["ok"; 15]);
    assert_eq!(m.dispatch(&mut cx, &Ev(Sig::B)), Some(innermost));
    assert_eq!(cx.counted, 1);
    let label = format!("l15.B{}", "[ok]".repeat(15));
    assert_eq!(GRAPH.label(innermost).to_string(), label);
    let beside = GRAPH.find("l15", "B", &["ok", "ok", "else"]);
    assert_eq!(GRAPH.label(beside).to_string(), "l15.B[ok][ok][else]");
}

#[test]
#[should_panic(expected = "the rows counted and the rows built differ")]
fn a_graph_of_fewer_rows_than_were_counted_is_refused() {
    let short = Graph::<3>::new().top("a", "").place("a", "").checked();
    assert_eq!(short.rows().len(), 3);
}

#[test]
#[should_panic(expected = "only the machine's initial transition may stand before its first state")]
fn a_transition_before_the_first_state_is_refused() {
    let _refused = Graph::<2>::new()
        .on(&["A"], Outcome::Target, "s", "")
        .place("s", "")
        .checked();
}

#[test]
#[should_panic(expected = "only the machine's initial transition may stand before its first state")]
fn a_history_before_the_first_state_is_refused() {
    let _refused = Graph::<3>::new()
        .top("s", "")
        .recall(Memory::Shallow, "s")
        .place("s", "")
        .checked();
}

#[test]
#[should_panic(expected = "state `s` has a row that names no state to lead to")]
fn an_initial_transition_to_no_state_is_refused() {
    let _refused = Graph::<4>::new()
        .top("s", "")
        .place("s", "")
        .begin("", "")
        .place("t", "s")
        .checked();
}

#[test]
#[should_panic(expected = "state `s` has a row that names no state to lead to")]
fn a_history_with_no_default_is_refused() {
    let _refused = Graph::<5>::new()
        .top("s", "")
        .place("s", "")
        .begin("t", "")
        .recall(Memory::Deep, "")
        .place("t", "s")
        .checked();
}

#[test]
#[should_panic(expected = "state `s` has a row that names no state to lead to")]
fn a_transition_into_the_history_of_no_state_is_refused() {
    let _refused = Graph::<3>::new()
        .top("s", "")
        .place("s", "")
        .on(&["A"], Outcome::History, "", "")
        .checked();
}

#[test]
#[should_panic(expected = "the machine's initial transition leads to no state")]
fn a_machine_whose_initial_transition_leads_nowhere_is_refused() {
    let _refused = Graph::<2>::new().top("", "").place("s", "").checked();
}

#[test]
fn a_machine_of_65535_rows_is_within_the_limit() {
    // An empty graph of the most rows is refused for the rows it lacks,
    // not for its size. It is too large for a test thread's stack.
    quiet_refusals();
    let stopped = std::thread::Builder::new()
        .stack_size(1 << 28)
        .spawn(|| {
            QUIET.with(|q| q.set(true));
            panic::catch_unwind(|| Graph::<{ NO_ROW as usize }>::new().checked()).map(|_| ())
        })
        .unwrap()
        .join()
        .unwrap();
    let Err(stopped) = stopped else {
        panic!("an empty graph is refused");
    };
    assert_eq!(
        said(stopped.as_ref()),
        "the rows counted and the rows built differ"
    );
}

#[test]
#[should_panic(expected = "state `s` is its own parent")]
fn a_state_that_is_its_own_parent_is_refused() {
    let _refused = Graph::<2>::new().top("s", "").place("s", "s").checked();
}

#[test]
#[should_panic(expected = "`else` is one of the notation's words")]
fn a_branch_outside_any_choice_may_not_be_named_else() {
    let _refused = Graph::<3>::new()
        .top("s", "")
        .place("s", "")
        .branch("else", Outcome::Internal, "", "", 0)
        .checked();
}

const NAMES: [&str; 7] = ["a", "b", "c", "d", "e", "else", "entry"];
const TRIGGERS: [&[&str]; 4] = [&["A"], &["B"], &["A", "B"], &[]];
const OUTCOMES: [Outcome; 6] = [
    Outcome::Target,
    Outcome::History,
    Outcome::Internal,
    Outcome::Pass,
    Outcome::Choice,
    Outcome::None,
];
/// How a rule's refusal starts: what the checker's `fail` is given first.
const REFUSALS: [&str; 11] = [
    "state `",
    "only the machine's initial transition may stand before its first state",
    "the machine's initial transition leads to no state",
    "`",
    "there is no state `",
    "the rows counted",
    "the items of state `",
    "the initial transition of `",
    "the history of `",
    "a machine has at most",
    "statechart: a rule is broken",
];
/// How a panic of the runtime starts, not one of a rule.
const RUNTIME: [&str; 3] = ["index out of bounds", "attempt to", "called `"];

thread_local! {
    /// Whether a panic on this thread is a refusal expected here, which
    /// is not printed.
    static QUIET: Cell<bool> = const { Cell::new(false) };
}

/// Leave the panics this test expects unprinted, and every other as it was.
fn quiet_refusals() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let before = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if !QUIET.with(Cell::get) {
                before(info);
            }
        }));
    });
}

fn below(tc: &TestCase, n: usize) -> usize {
    tc.draw(gs::integers::<usize>().min_value(0).max_value(n - 1))
}

/// A parent's name: none, or one of the names.
fn parent(tc: &TestCase) -> &'static str {
    if tc.draw(gs::booleans()) {
        ""
    } else {
        NAMES[below(tc, NAMES.len())]
    }
}

/// Any row, made of a few names.
fn any_row(tc: &TestCase) -> Row {
    let name = NAMES[below(tc, NAMES.len())];
    let other = parent(tc);
    let action = if tc.draw(gs::booleans()) { "x" } else { "" };
    let outcome = OUTCOMES[below(tc, OUTCOMES.len())];
    let g = Graph::<1>::new();
    let g = match below(tc, 8) {
        0 => g.top(name, action),
        1 => g.place(name, other),
        2 => g.edge(Kind::Entry, action),
        3 => g.edge(Kind::Exit, action),
        4 => g.recall([Memory::Shallow, Memory::Deep][below(tc, 2)], name),
        5 => g.on(TRIGGERS[below(tc, TRIGGERS.len())], outcome, name, action),
        6 => g.branch(other, outcome, name, action, below(tc, 3) as u8),
        _ => g.begin(name, action),
    };
    g.rows()[0]
}

/// The graph whose builder makes `rows`.
fn built(rows: &[Row]) -> Graph<ROWS> {
    rows.iter()
        .fold(Graph::new(), |g, r| call(g, r, r.target(), r.parent()))
}

/// `g` with the builder's call for `r`, its target `target` and its parent
/// `parent`.
fn call<const N: usize>(
    g: Graph<N>,
    r: &Row,
    target: &'static str,
    parent: &'static str,
) -> Graph<N> {
    match r.kind() {
        Kind::State => g.place(r.name(), parent),
        Kind::Entry | Kind::Exit => g.edge(r.kind(), r.action()),
        Kind::Initial => g.begin(target, r.action()),
        Kind::History => g.recall(r.memory(), target),
        Kind::Transition | Kind::Choice if r.depth() == 0 => {
            g.on(r.triggers(), r.outcome(), target, r.action())
        }
        Kind::Transition | Kind::Choice | Kind::Branch => {
            g.branch(r.name(), r.outcome(), target, r.action(), r.depth())
        }
    }
}

/// `r` made again with target `target` and parent `parent`.
fn remade(r: &Row, target: &'static str, parent: &'static str) -> Row {
    call(Graph::<1>::new(), r, target, parent).rows()[0]
}

/// `rows`, spoiled once.
fn spoil(tc: &TestCase, rows: &mut [Row]) {
    let at = below(tc, rows.len());
    match below(tc, 4) {
        0 => rows[at] = any_row(tc),
        1 => rows.swap(at, below(tc, rows.len())),
        2 => rows[at] = remade(&rows[at], NAMES[below(tc, NAMES.len())], rows[at].parent()),
        _ => rows[at] = remade(&rows[at], rows[at].target(), parent(tc)),
    }
}

/// The rows, one a line, each as its builder is called.
fn shown(rows: &[Row]) -> String {
    rows.iter()
        .map(|r| {
            format!(
                "{:?} {:?} {:?} -> {:?} up {:?} [{}] {:?} at {}\n",
                r.kind(),
                r.name(),
                r.triggers(),
                r.target(),
                r.parent(),
                r.action(),
                r.outcome(),
                r.depth()
            )
        })
        .collect()
}

/// What a panic said, as text.
fn said(stopped: &(dyn std::any::Any + Send)) -> String {
    stopped
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| stopped.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_default()
}

/// Every name of an accepted graph resolved to a row of the right kind.
fn resolved(rows: &[Row]) {
    assert_eq!(rows.len(), ROWS);
    for (i, r) in rows.iter().enumerate() {
        if r.kind() == Kind::State {
            assert!(r.level() <= LEVELS_MOST);
            if r.up() == NO_ROW {
                assert!(r.parent().is_empty() && r.level() == 0, "row {i}");
            } else {
                let up = &rows[usize::from(r.up())];
                assert!(
                    usize::from(r.up()) < i && up.kind() == Kind::State,
                    "row {i}"
                );
                assert_eq!(
                    (up.name(), up.level() + 1),
                    (r.parent(), r.level()),
                    "row {i}"
                );
            }
        }
        if !r.target().is_empty() {
            let to = rows.get(usize::from(r.to())).map(|t| (t.kind(), t.name()));
            assert_eq!(to, Some((Kind::State, r.target())), "row {i}'s target");
        }
        if i > 0 {
            let owner = rows.get(usize::from(r.owner()));
            assert!(
                owner.is_some_and(|o| o.kind() == Kind::State),
                "row {i}'s owner"
            );
        }
    }
}

#[hegel::test(derandomize = true, database = None::<String>, test_cases = 600)]
fn a_graph_is_refused_by_a_rule_or_accepted_whole(tc: TestCase) {
    quiet_refusals();
    let (good, _) = random::graph(&tc);
    let mut rows = good.rows().to_vec();
    for _ in 0..below(&tc, 3) {
        spoil(&tc, &mut rows);
    }
    // A row before the first state other than the machine's initial
    // transition belongs to no state, and an outcome with an empty target
    // names none: the checker refuses both by a rule (`check.rs`,
    // `states_placed` and `targets_found`), so they are drawn too.
    let g = built(&rows);
    QUIET.with(|q| q.set(true));
    let checked = panic::catch_unwind(AssertUnwindSafe(|| g.checked()));
    QUIET.with(|q| q.set(false));
    match checked {
        Ok(graph) => {
            resolved(graph.rows());
            assert_eq!(built(graph.rows()).checked().rows(), graph.rows());
        }
        Err(stopped) => {
            let text = said(stopped.as_ref());
            assert!(
                REFUSALS.iter().any(|r| text.starts_with(r))
                    && !RUNTIME.iter().any(|r| text.starts_with(r)),
                "refused otherwise than by a rule: {text}\n{}",
                shown(&rows)
            );
        }
    }
}
