// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The examples whose state spaces have no end (timers, interaction,
//! last-writer-wins register, Raft): a run ends at its depth bound and
//! names it, with no counterexample within it; a deliberate bug in each
//! found, on the shortest path; and their command lines.

#[path = "../../examples/interaction.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod interaction;

#[path = "../../examples/lww-register.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod lww_register;

#[path = "../../examples/raft.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod raft;

#[path = "../../examples/timers.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod timers;

use std::fmt::Debug;
use std::hash::Hash;
use ultrastate_sweep::{
    ActorModelAction, Bound, Checker, DiscoveryClassification, Id, Model, Network, SweepError,
};

/// That `checker` ended at the depth bound `depth`, with no discovery of
/// the properties named `safe`.
fn ends_at_depth<M: Model>(checker: &Checker<M>, depth: usize, safe: &[&'static str])
where
    M::State: Hash + Clone,
    M::Action: Clone,
{
    match checker.outcome() {
        Err(SweepError::Bounded {
            bound: Bound::Depth(at),
            receipt,
        }) => {
            assert_eq!(at, depth);
            assert_eq!(receipt.depth(), depth);
        }
        other => panic!("expected the depth bound, got {other:?}"),
    }
    for name in safe {
        assert!(checker.discovery(name).is_none(), "{name}");
    }
}

/// The actions of `checker`'s discovery of the property named `name`, a
/// counterexample.
fn counterexample<M: Model>(checker: &Checker<M>, name: &'static str) -> Vec<M::Action>
where
    M::State: Hash + Clone + Debug + PartialEq,
    M::Action: Clone + Debug + PartialEq,
{
    match checker.assert_no_discovery(name) {
        Err(SweepError::Discovered {
            property,
            classification: DiscoveryClassification::Counterexample,
            ..
        }) if property == name => {}
        other => panic!("expected a counterexample of {name}, got {other:?}"),
    }
    checker.discovery(name).unwrap().into_actions()
}

#[test]
fn timers_end_at_the_depth_bound() {
    let checker = timers::PingerModelCfg {
        server_count: 3,
        network: Network::new_unordered_nonduplicating([]),
        forgets_the_no_op: false,
    }
    .into_model()
    .checker()
    .max_depth(4)
    .spawn_bfs()
    .join();
    ends_at_depth(&checker, 4, &["true", "every timer stays set"]);
    timers::run(&["check".to_owned(), "3".to_owned(), "ordered".to_owned()]);
    timers::run(&[]);
}

#[test]
fn a_timer_not_set_again_is_found() {
    let checker = timers::PingerModelCfg {
        server_count: 3,
        network: Network::new_unordered_nonduplicating([]),
        forgets_the_no_op: true,
    }
    .into_model()
    .checker()
    .max_depth(4)
    .spawn_bfs()
    .join();
    assert_eq!(
        counterexample(&checker, "every timer stays set"),
        [ActorModelAction::Timeout(
            Id::from(0),
            timers::PingerTimer::NoOp
        )]
    );
}

#[test]
fn interaction_ends_at_the_depth_bound() {
    let checker = interaction::checked_model()
        .checker()
        .max_depth(8)
        .spawn_bfs()
        .join();
    ends_at_depth(&checker, 8, &[]);
    interaction::run(&["check".to_owned(), "6".to_owned()]);
    interaction::run(&[]);
}

#[test]
fn a_counter_that_loses_increments_is_found_never_to_succeed() {
    // On an ordered network, which delivers each message once and in the
    // order sent, the space is finite: the client succeeds in every run, or
    // a run ends without it.
    let on_ordered = |loses_increments| {
        interaction::checked(interaction::model_with(loses_increments))
            .init_network(Network::new_ordered([]))
            .checker()
            .spawn_bfs()
            .join()
    };
    let correct = on_ordered(false).assert_properties().unwrap();
    assert!(correct.states() > 1, "{correct}");
    let checker = on_ordered(true);
    let (client, counter) = (Id::from(0), Id::from(1));
    let deliver = |src, dst, msg| ActorModelAction::Deliver { src, dst, msg };
    // The increment, delivered and lost; the count asked for, and 0 given.
    let shortest = [
        ActorModelAction::Timeout(client, interaction::InputTimer::ClientInput),
        deliver(client, counter, interaction::Msg::IncrementRequest(3)),
        ActorModelAction::Timeout(client, interaction::InputTimer::ClientQuery),
        deliver(client, counter, interaction::Msg::ReportRequest()),
        deliver(counter, client, interaction::Msg::ReplyCount(0)),
    ];
    assert_eq!(counterexample(&checker, "success"), shortest);
    checker.assert_discovery("success", &shortest).unwrap();
}

#[test]
fn lww_register_ends_at_the_depth_bound() {
    let checker = lww_register::build_checker(2)
        .max_depth(4)
        .spawn_dfs()
        .join();
    ends_at_depth(&checker, 4, &["eventually consistent"]);
    lww_register::run(&["check".to_owned(), "2".to_owned(), "3".to_owned()]);
    lww_register::run(&[]);
}

#[test]
fn replicas_that_break_ties_by_arrival_are_found_to_disagree() {
    // Within clocks that do not move, each replica writes at most once, at
    // the same time as any other: the space is finite.
    let within = |ties_by_arrival| {
        lww_register::model_with(2, ties_by_arrival)
            .within_boundary(|_, state| lww_register::clocks_unmoved(state))
            .checker()
            .spawn_bfs()
            .join()
    };
    let correct = within(false).assert_properties().unwrap();
    assert!(correct.states() > 1, "{correct}");
    let checker = within(true);
    let found = counterexample(&checker, "eventually consistent");
    // Each replica writes, and each write reaches both.
    assert_eq!(found.len(), 6, "{found:#?}");
    checker
        .assert_discovery("eventually consistent", &found)
        .unwrap();
}

#[test]
fn raft_ends_at_the_depth_bound() {
    let checker = raft::RaftModelCfg {
        server_count: 3,
        network: Network::new_unordered_nonduplicating([]),
        votes_twice: false,
    }
    .into_model()
    .checker()
    .max_depth(6)
    .spawn_bfs()
    .join();
    ends_at_depth(&checker, 6, &["Election Safety", "State Machine Safety"]);
    raft::run(&["check".to_owned(), "3".to_owned(), "4".to_owned()]);
    raft::run(&[]);
}

#[test]
fn a_server_that_votes_twice_in_a_term_is_found_to_elect_two_leaders() {
    let checker = raft::RaftModelCfg {
        server_count: 3,
        network: Network::new_unordered_nonduplicating([]),
        votes_twice: true,
    }
    .into_model()
    .checker()
    .max_depth(6)
    .spawn_bfs()
    .join();
    let found = counterexample(&checker, "Election Safety");
    // Two candidates in one term, and a voter that grants both.
    assert_eq!(found.len(), 6, "{found:#?}");
    checker.assert_discovery("Election Safety", &found).unwrap();
}
