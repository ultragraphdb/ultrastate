// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Actor models: the states they visit, their networks, timers, crashes and random choices.

use crate::utils_tests::ping_pong::{PingPongActor, PingPongCfg, PingPongMsg, PingPongMsg::*};
use std::borrow::Cow;
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;
use ultrastate_sweep::{
    model_timeout, Actor, ActorModel, ActorModelAction, ActorModelAction::*, ActorModelState,
    Envelope, Expectation, Id, LossyNetwork, Model, Network, Out, PathRecorder, RandomChoices,
    StateRecorder, Timers,
};

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "a table of the states expected, ported whole"
)]
fn visits_expected_states() {
    // helper to make the test more concise
    let states_and_network =
        |states: Vec<u32>, envelopes: Vec<Envelope<_>>, last_msg: Option<Envelope<PingPongMsg>>| {
            let states_len = states.len();
            let timers_set = vec![Timers::new(); states_len];
            let crashed = vec![false; states.len()];
            ActorModelState::<PingPongActor, (u32, u32)>::new(
                states.into_iter().map(Arc::new).collect::<Vec<_>>(),
                Network::new_unordered_duplicating_with_last_msg(envelopes, last_msg),
                timers_set,
                vec![RandomChoices::default(); states_len],
                crashed,
                (0_u32, 0_u32), // constant as `maintains_history: false`
                vec![None; states_len],
            )
        };

    let (recorder, accessor) = StateRecorder::new_with_accessor();
    let checker = PingPongCfg {
        maintains_history: false,
        max_nat: 1,
    }
    .into_model()
    .lossy_network(LossyNetwork::Yes)
    .checker()
    .visitor(recorder)
    .spawn_bfs()
    .join();
    assert_eq!(checker.outcome().unwrap().states(), 14);

    let state_space = accessor();
    assert_eq!(state_space.len(), 14); // same as the generated count
    #[rustfmt::skip]
    assert_eq!(HashSet::<_>::from_iter(state_space), HashSet::from_iter(vec![
        // When the network loses no messages...
        states_and_network(
            vec![0, 0],
            vec![Envelope::new(Id::from(0), Id::from(1), Ping(0))],
            None),
        states_and_network(
            vec![0, 1],
            vec![
                Envelope::new(Id::from(0), Id::from(1), Ping(0)),
                Envelope::new(Id::from(1), Id::from(0), Pong(0)),
            ],
            Some(Envelope::new(Id::from(0), Id::from(1), Ping(0)))),
        states_and_network(
            vec![1, 1],
            vec![
                Envelope::new(Id::from(0), Id::from(1), Ping(0)),
                Envelope::new(Id::from(1), Id::from(0), Pong(0)),
                Envelope::new(Id::from(0), Id::from(1), Ping(1)),
            ],
            Some(Envelope::new(Id::from(1), Id::from(0), Pong(0)))),

        // When the network loses the message for pinger-ponger state (0, 0)...
        states_and_network(
            vec![0, 0],
            Vec::new(),
            None),

        // When the network loses a message for pinger-ponger state (0, 1)
        states_and_network(
            vec![0, 1],
            vec![Envelope::new(Id::from(1), Id::from(0), Pong(0))],
            Some(Envelope::new(Id::from(0), Id::from(1), Ping(0)))),
        states_and_network(
            vec![0, 1],
            vec![Envelope::new(Id::from(0), Id::from(1), Ping(0))],
            Some(Envelope::new(Id::from(0), Id::from(1), Ping(0)))),
        states_and_network(
            vec![0, 1],
            Vec::new(),
            Some(Envelope::new(Id::from(0), Id::from(1), Ping(0)))),

        // When the network loses a message for pinger-ponger state (1, 1)
        states_and_network(
            vec![1, 1],
            vec![
                Envelope::new(Id::from(1), Id::from(0), Pong(0)),
                Envelope::new(Id::from(0), Id::from(1), Ping(1)),
            ],
            Some(Envelope::new(Id::from(1), Id::from(0), Pong(0)))),
        states_and_network(
            vec![1, 1],
            vec![
                Envelope::new(Id::from(0), Id::from(1), Ping(0)),
                Envelope::new(Id::from(0), Id::from(1), Ping(1)),
            ],
            Some(Envelope::new(Id::from(1), Id::from(0), Pong(0)))),
        states_and_network(
            vec![1, 1],
            vec![
                Envelope::new(Id::from(0), Id::from(1), Ping(0)),
                Envelope::new(Id::from(1), Id::from(0), Pong(0)),
            ],
            Some(Envelope::new(Id::from(1), Id::from(0), Pong(0)))),
        states_and_network(
            vec![1, 1],
            vec![Envelope::new(Id::from(0), Id::from(1), Ping(1))],
            Some(Envelope::new(Id::from(1), Id::from(0), Pong(0)))),
        states_and_network(
            vec![1, 1],
            vec![Envelope::new(Id::from(1), Id::from(0), Pong(0))],
            Some(Envelope::new(Id::from(1), Id::from(0), Pong(0)))),
        states_and_network(
            vec![1, 1],
            vec![Envelope::new(Id::from(0), Id::from(1), Ping(0))],
            Some(Envelope::new(Id::from(1), Id::from(0), Pong(0)))),
        states_and_network(
            vec![1, 1],
            Vec::new(),
            Some(Envelope::new(Id::from(1), Id::from(0), Pong(0)))),
    ]));
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "an actor declared in the test, ported whole"
)]
fn no_op_depends_on_network() {
    #[derive(Clone)]
    enum MyActor {
        Client { server: Id },
        Server,
    }
    #[derive(Clone, Debug, Eq, Hash, PartialEq, Ord, PartialOrd)]
    enum Msg {
        Ignored,
        Interesting,
    }
    impl Actor for MyActor {
        type Msg = Msg;
        type State = String;
        type Timer = ();
        type Random = ();
        type Storage = ();
        fn on_start(
            &self,
            _id: Id,
            _storage: &Option<Self::Storage>,
            o: &mut Out<Self>,
        ) -> Self::State {
            if let MyActor::Client { server } = self {
                o.send(*server, Msg::Ignored);
                o.send(*server, Msg::Interesting);
            }
            "Awaiting an interesting message.".to_string()
        }
        fn on_msg(
            &self,
            _: Id,
            state: &mut Cow<Self::State>,
            _: Id,
            msg: Self::Msg,
            _: &mut Out<Self>,
        ) {
            if msg == Msg::Interesting {
                *state.to_mut() = "Got an interesting message.".to_string();
            }
        }
    }

    let model = ActorModel::new((), ())
        .actor(MyActor::Client { server: 1.into() })
        .actor(MyActor::Server)
        .lossy_network(LossyNetwork::No)
        .property(Expectation::Always, "Check everything", |_, _| true);
    assert_eq!(
        model
            .clone()
            .init_network(Network::new_unordered_duplicating([]))
            .checker()
            .spawn_bfs()
            .join()
            .outcome()
            .unwrap()
            .states(),
        2 // initial and delivery of Interesting
    );
    assert_eq!(
        model
            .clone()
            .init_network(Network::new_unordered_nonduplicating([]))
            .checker()
            .spawn_bfs()
            .join()
            .outcome()
            .unwrap()
            .states(),
        2 // initial and delivery of Interesting
    );
    assert_eq!(
        model
            .clone()
            .init_network(Network::new_ordered([]))
            .checker()
            .spawn_bfs()
            .join()
            .outcome()
            .unwrap()
            .states(),
        3 // initial, delivery of Uninteresting, and subsequent delivery of Interesting
    );
}

#[test]
fn maintains_fixed_delta_despite_lossy_duplicating_network() {
    let checker = PingPongCfg {
        max_nat: 5,
        maintains_history: false,
    }
    .into_model()
    .lossy_network(LossyNetwork::Yes)
    .checker()
    .spawn_bfs()
    .join();
    assert_eq!(checker.outcome().unwrap().states(), 4_094);
    checker.assert_no_discovery("delta within 1").unwrap();
}

#[test]
fn a_duplicate_ping_counted_again_is_found_to_break_the_delta() {
    let checker = PingPongCfg {
        max_nat: 5,
        maintains_history: false,
    }
    .into_model_with(true)
    .checker()
    .spawn_bfs()
    .join();
    // The shortest: the first ping delivered, and its duplicate after it.
    let ping = Deliver {
        src: Id::new(0),
        dst: Id::new(1),
        msg: Ping(0),
    };
    let found = checker.discovery("delta within 1").unwrap();
    assert_eq!(
        found.last_state().actor_states(),
        [Arc::new(0), Arc::new(2)]
    );
    assert_eq!(found.into_actions(), [ping.clone(), ping.clone()]);
    checker
        .assert_discovery("delta within 1", &[ping.clone(), ping])
        .unwrap();
}

#[test]
fn may_never_reach_max_on_lossy_network() {
    let checker = PingPongCfg {
        max_nat: 5,
        maintains_history: false,
    }
    .into_model()
    .lossy_network(LossyNetwork::Yes)
    .checker()
    .spawn_bfs()
    .join();
    assert_eq!(checker.outcome().unwrap().states(), 4_094);

    // can lose the first message and get stuck, for example
    checker
        .assert_discovery(
            "must reach max",
            &[Drop(Envelope::new(Id::new(0), Id::new(1), Ping(0)))],
        )
        .unwrap();
}

#[test]
fn eventually_reaches_max_on_perfect_delivery_network() {
    let checker = PingPongCfg {
        max_nat: 5,
        maintains_history: false,
    }
    .into_model()
    .init_network(Network::new_unordered_nonduplicating([]))
    .lossy_network(LossyNetwork::No)
    .checker()
    .spawn_bfs()
    .join();
    assert_eq!(checker.outcome().unwrap().states(), 11);
    checker.assert_no_discovery("must reach max").unwrap();
}

#[test]
fn can_reach_max() {
    let checker = PingPongCfg {
        max_nat: 5,
        maintains_history: false,
    }
    .into_model()
    .lossy_network(LossyNetwork::No)
    .checker()
    .spawn_bfs()
    .join();
    assert_eq!(checker.outcome().unwrap().states(), 11);
    assert_eq!(
        checker
            .discovery("can reach max")
            .unwrap()
            .last_state()
            .actor_states(),
        // The first state found to reach the maximum, which breadth-first
        // search on one thread finds by the shortest path.
        vec![Arc::new(4), Arc::new(5)]
    );
}

#[test]
fn might_never_reach_beyond_max() {
    // ^ and in fact will never. This is a subtle distinction: we're exercising a
    //   falsifiable liveness property here (eventually must exceed max), whereas "will never"
    //   refers to a verifiable safety property (always will not exceed).

    let checker = PingPongCfg {
        max_nat: 5,
        maintains_history: false,
    }
    .into_model()
    .init_network(Network::new_unordered_nonduplicating([]))
    .lossy_network(LossyNetwork::No)
    .checker()
    .spawn_bfs()
    .join();
    assert_eq!(checker.outcome().unwrap().states(), 11);

    // this is an example of a liveness property that fails to hold (due to the boundary)
    assert_eq!(
        checker
            .discovery("must exceed max")
            .unwrap()
            .last_state()
            .actor_states(),
        vec![Arc::new(5), Arc::new(5)]
    );
}

#[test]
fn handles_undeliverable_messages() {
    assert_eq!(
        ActorModel::new((), ())
            .actor(())
            .property(Expectation::Always, "unused", |_, _| true) // force full traversal
            .init_network(Network::new_unordered_duplicating([Envelope::new(
                0.into(),
                99.into(),
                ()
            )]))
            .checker()
            .spawn_bfs()
            .join()
            .outcome()
            .unwrap()
            .states(),
        1
    );
}

#[test]
fn handles_ordered_network_flag() {
    #[derive(Clone)]
    struct OrderedNetworkActor;
    impl Actor for OrderedNetworkActor {
        type Msg = u8;
        type State = Vec<u8>;
        type Timer = ();
        type Random = ();
        type Storage = ();
        fn on_start(
            &self,
            id: Id,
            _storage: &Option<Self::Storage>,
            o: &mut Out<Self>,
        ) -> Self::State {
            if id == 0.into() {
                // Count down.
                o.send(1.into(), 2);
                o.send(1.into(), 1);
            }
            Vec::new()
        }
        fn on_msg(
            &self,
            _: Id,
            state: &mut Cow<Self::State>,
            _: Id,
            msg: Self::Msg,
            _: &mut Out<Self>,
        ) {
            state.to_mut().push(msg);
        }
    }

    let model = ActorModel::new((), ())
        .actors(vec![OrderedNetworkActor, OrderedNetworkActor])
        .property(Expectation::Always, "", |_, _| true)
        .init_network(Network::new_unordered_nonduplicating([]));

    // Fewer states if network is ordered.
    let (recorder, accessor) = StateRecorder::new_with_accessor();
    let _checker = model
        .clone()
        .init_network(Network::new_ordered([]))
        .checker()
        .visitor(recorder)
        .spawn_bfs()
        .join();
    let recipient_states: BTreeSet<Vec<u8>> = accessor()
        .into_iter()
        .map(|s| (*s.actor_states()[1]).clone())
        .collect();
    assert_eq!(
        recipient_states,
        BTreeSet::from([vec![], vec![2], vec![2, 1]])
    );

    // More states if network is not ordered.
    let (unordered_recorder, unordered_accessor) = StateRecorder::new_with_accessor();
    let _unordered = model
        .init_network(Network::new_unordered_nonduplicating([]))
        .checker()
        .visitor(unordered_recorder)
        .spawn_bfs()
        .join();
    let unordered_recipient_states: BTreeSet<Vec<u8>> = unordered_accessor()
        .into_iter()
        .map(|s| (*s.actor_states()[1]).clone())
        .collect();
    assert_eq!(
        unordered_recipient_states,
        BTreeSet::from([vec![], vec![1], vec![2], vec![1, 2], vec![2, 1]]),
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "an actor declared in the test, ported whole"
)]
fn unordered_network_has_a_bug() {
    // Imagine that actor 1 sends two copies of a message to actor 2. An earlier implementation
    // used a set to track envelopes in an unordered network even if it was lossy, and
    // therefore could not distinguish between dropping/delivering 1 message vs multiple
    // pending copies of the same message.

    fn enumerate_action_sequences(
        lossy: LossyNetwork,
        init_network: Network<()>,
    ) -> HashSet<Vec<ActorModelAction<(), (), ()>>> {
        // There are two actors, and the first sends the same two messages to the second, which
        // counts them.
        struct A;
        impl Actor for A {
            type Msg = ();
            type State = usize; // receipt count
            type Timer = ();
            type Random = ();
            type Storage = ();

            fn on_start(
                &self,
                id: Id,
                _storage: &Option<Self::Storage>,
                o: &mut Out<Self>,
            ) -> Self::State {
                if id == 0.into() {
                    o.send(1.into(), ());
                    o.send(1.into(), ());
                }
                0
            }
            fn on_msg(
                &self,
                _: Id,
                state: &mut Cow<Self::State>,
                _: Id,
                _: Self::Msg,
                _: &mut Out<Self>,
            ) {
                *state.to_mut() += 1;
            }
        }

        // Return the actions taken for each path based on the specified network
        // characteristics.
        let (recorder, accessor) = PathRecorder::new_with_accessor();
        let _checker = ActorModel::new((), ())
            .actors([A, A])
            .init_network(init_network)
            .lossy_network(lossy)
            .property(Expectation::Always, "force visiting all states", |_, _| {
                true
            })
            .within_boundary(|_, s| *s.actor_states()[1] < 4)
            .checker()
            .visitor(recorder)
            .spawn_dfs()
            .join();
        accessor().into_iter().map(|p| p.into_actions()).collect()
    }

    // The actions are named here for brevity. These implement `Copy`.
    let deliver = ActorModelAction::<(), (), ()>::Deliver {
        src: 0.into(),
        msg: (),
        dst: 1.into(),
    };
    let drop = ActorModelAction::<(), (), ()>::Drop(Envelope::new(0.into(), 1.into(), ()));

    // Ordered networks can deliver/drop both messages.
    let ordered_lossless = enumerate_action_sequences(LossyNetwork::No, Network::new_ordered([]));
    assert!(ordered_lossless.contains(&vec![deliver.clone(), deliver.clone()]));
    assert!(!ordered_lossless.contains(&vec![deliver.clone(), deliver.clone(), deliver.clone()]));
    let ordered_lossy = enumerate_action_sequences(LossyNetwork::Yes, Network::new_ordered([]));
    assert!(ordered_lossy.contains(&vec![deliver.clone(), deliver.clone()]));
    assert!(ordered_lossy.contains(&vec![deliver.clone(), drop.clone()])); // same state as "drop, deliver"
    assert!(ordered_lossy.contains(&vec![drop.clone(), drop.clone()]));

    // Unordered duplicating networks can deliver/drop duplicates.
    //
    // IMPORTANT: in the context of a duplicating network, "dropping" must either entail:
    //            (1) a no-op or (2) never delivering again. This implementation favors the
    //            latter.
    let unord_dup_lossless =
        enumerate_action_sequences(LossyNetwork::No, Network::new_unordered_duplicating([]));
    assert!(unord_dup_lossless.contains(&vec![deliver.clone(), deliver.clone(), deliver.clone()]));
    let unord_dup_lossy =
        enumerate_action_sequences(LossyNetwork::Yes, Network::new_unordered_duplicating([]));
    assert!(unord_dup_lossy.contains(&vec![deliver.clone(), deliver.clone(), deliver.clone()]));
    assert!(unord_dup_lossy.contains(&vec![deliver.clone(), deliver.clone(), drop.clone()]));
    assert!(unord_dup_lossy.contains(&vec![deliver.clone(), drop.clone()]));
    assert!(unord_dup_lossy.contains(&vec![drop.clone()]));
    assert!(!unord_dup_lossy.contains(&vec![drop.clone(), deliver.clone()])); // b/c drop means "never deliver again"

    // Unordered nonduplicating networks can deliver/drop both messages.
    let unord_nondup_lossless =
        enumerate_action_sequences(LossyNetwork::No, Network::new_unordered_nonduplicating([]));
    assert!(unord_nondup_lossless.contains(&vec![deliver.clone(), deliver.clone()]));
    let unord_nondup_lossy =
        enumerate_action_sequences(LossyNetwork::Yes, Network::new_unordered_nonduplicating([]));
    assert!(unord_nondup_lossy.contains(&vec![deliver.clone(), drop.clone()]));
    assert!(unord_nondup_lossy.contains(&vec![drop.clone(), drop.clone()]));
}

#[test]
fn resets_timer() {
    struct TestActor;
    impl Actor for TestActor {
        type State = ();
        type Msg = ();
        type Timer = ();
        type Random = ();
        type Storage = ();
        fn on_start(&self, _: Id, _: &Option<Self::Storage>, o: &mut Out<Self>) {
            o.set_timer((), model_timeout());
        }
        fn on_msg(&self, _: Id, _: &mut Cow<Self::State>, _: Id, _: Self::Msg, _: &mut Out<Self>) {}
    }

    // Init state with timer, followed by next state without timer.
    assert_eq!(
        ActorModel::new((), ())
            .actor(TestActor)
            .property(Expectation::Always, "unused", |_, _| true) // force full traversal
            .checker()
            .spawn_bfs()
            .join()
            .outcome()
            .unwrap()
            .states(),
        2
    );
}

#[test]
fn choose_random() {
    #[derive(Hash, PartialEq, Eq, Debug, Clone, Ord, PartialOrd)]
    enum TestRandom {
        Choice1,
        Choice2,
        Choice3,
    }

    struct TestActor;
    impl Actor for TestActor {
        type State = Option<TestRandom>;
        type Msg = ();
        type Timer = ();
        type Random = TestRandom;
        type Storage = ();
        fn on_start(
            &self,
            _: Id,
            _: &Option<Self::Storage>,
            o: &mut Out<Self>,
        ) -> Option<TestRandom> {
            o.choose_random(
                "key1",
                vec![
                    TestRandom::Choice1,
                    TestRandom::Choice2,
                    TestRandom::Choice3,
                ],
            );
            None
        }
        fn on_msg(&self, _: Id, _: &mut Cow<Self::State>, _: Id, _: Self::Msg, _: &mut Out<Self>) {}
        fn on_random(
            &self,
            _: Id,
            state: &mut Cow<Self::State>,
            random: &Self::Random,
            _: &mut Out<Self>,
        ) {
            *state.to_mut() = Some(random.clone());
        }
    }

    // Init state with a random choice, followed by 3 possible next states.
    assert_eq!(
        ActorModel::new((), ())
            .actor(TestActor)
            .property(Expectation::Always, "unused", |_, _| true) // force full traversal
            .checker()
            .spawn_bfs()
            .join()
            .outcome()
            .unwrap()
            .states(),
        4
    );
}

#[test]
fn overwrite_choose_random() {
    #[derive(Hash, PartialEq, Eq, Debug, Clone, Ord, PartialOrd)]
    enum TestRandom {
        Choice1,
        Choice2,
        Choice3,
    }

    struct TestActor;
    impl Actor for TestActor {
        type State = Vec<TestRandom>;
        type Msg = ();
        type Timer = ();
        type Random = TestRandom;
        type Storage = ();
        fn on_start(&self, _: Id, _: &Option<Self::Storage>, o: &mut Out<Self>) -> Vec<TestRandom> {
            o.choose_random("key1", vec![TestRandom::Choice1]);
            o.choose_random("key2", vec![TestRandom::Choice2, TestRandom::Choice3]);
            Vec::new()
        }
        fn on_msg(&self, _: Id, _: &mut Cow<Self::State>, _: Id, _: Self::Msg, _: &mut Out<Self>) {}
        fn on_random(
            &self,
            _: Id,
            state: &mut Cow<Self::State>,
            random: &Self::Random,
            o: &mut Out<Self>,
        ) {
            if *random == TestRandom::Choice1 {
                // If choice1 is chosen, set "key2" to just Choice3.
                // If "key2" hasn't been taken yet, this will reduce the choice from [2,3] to
                //    just [3].
                // If "key2" has already been taken, this will allow the actor to choose "key2"
                //    again, this time with just one option ([Choice3]).
                o.choose_random("key2", vec![TestRandom::Choice3]);
            }
            state.to_mut().push(random.clone());
        }
    }

    //      /-> key1:Choice1 -> key2:Choice3
    // Init --> key2:Choice2 -> key1:Choice1 -> key2:Choice3
    //      \-> key2:Choice3 -> key1:Choice1 -> key2:Choice3
    assert_eq!(
        ActorModel::new((), ())
            .actor(TestActor)
            .property(Expectation::Always, "unused", |_, _| true) // force full traversal
            .checker()
            .spawn_bfs()
            .join()
            .outcome()
            .unwrap()
            .states(),
        9
    );
}

#[test]
fn crash_test() {
    #[derive(Clone)]
    struct TestActor;
    impl Actor for TestActor {
        type Msg = ();
        type Timer = ();
        type State = ();
        type Storage = ();
        type Random = ();
        fn on_start(
            &self,
            _id: Id,
            _storage: &Option<Self::Storage>,
            _o: &mut Out<Self>,
        ) -> Self::State {
        }
    }

    assert_eq!(
        ActorModel::new((), ())
            .actors(vec![TestActor; 3])
            .max_crashes(1)
            .property(Expectation::Always, "unused", |_, _| true) // force full traversal
            .checker()
            .spawn_bfs()
            .join()
            .outcome()
            .unwrap()
            .states(),
        // comb(3, 1) + 1 (no actor is crashed) = 3 + 1 = 4
        4
    )
}

#[test]
fn recover_test() {
    #[derive(Clone)]
    struct TestActor(usize); // carry a counter to limit the model space
    #[derive(Clone, Debug, PartialEq, Hash)]
    struct TestState {
        volatile: usize,
        non_volatile: usize,
    }
    #[derive(Clone, Debug, PartialEq, Hash)]
    struct TestStorage {
        non_volatile: usize,
    }

    impl Actor for TestActor {
        type Msg = ();
        type Timer = ();
        type State = TestState;
        type Storage = TestStorage;
        type Random = ();

        fn on_start(
            &self,
            _id: Id,
            storage: &Option<Self::Storage>,
            o: &mut Out<Self>,
        ) -> Self::State {
            o.set_timer((), model_timeout());
            if let Some(storage) = storage {
                Self::State {
                    volatile: 0,
                    non_volatile: storage.non_volatile, // restore non-volatile state from `storage`
                }
            } else {
                Self::State {
                    volatile: 0,
                    non_volatile: 0, // no available `storage`
                }
            }
        }

        fn on_timeout(
            &self,
            _id: Id,
            state: &mut Cow<Self::State>,
            _timer: &Self::Timer,
            o: &mut Out<Self>,
        ) {
            let state = state.to_mut();
            state.volatile += 1;
            state.non_volatile += 1;
            o.save(TestStorage {
                non_volatile: state.non_volatile,
            });
            if state.non_volatile < self.0 {
                // restore the timer
                o.set_timer((), model_timeout());
            }
        }
    }

    let checker = ActorModel::new((), ())
        .actor(TestActor(3))
        .property(Expectation::Sometimes, "recovered", |_, state| {
            let actor_state = state.actor_states().first().unwrap();
            actor_state.non_volatile > actor_state.volatile
        })
        .max_crashes(1)
        // A recovery sets the timer again, so the count grows without end:
        // the boundary keeps the space finite, and the run exhaustive.
        .within_boundary(|_, state| state.actor_states()[0].non_volatile <= 3)
        .checker()
        .spawn_bfs()
        .join();
    let _path = checker.assert_any_discovery("recovered").unwrap();
    let _receipt = checker.assert_properties().unwrap();
}
