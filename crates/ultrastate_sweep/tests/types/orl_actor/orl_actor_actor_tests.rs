// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An ordered reliable link over a lossy duplicating network.

use std::borrow::Cow;
use ultrastate_sweep::{
    Actor, ActorModel, ActorModelAction, Expectation, Id, LossyNetwork, Model, Network, OrlActor,
    OrlMsg, Out,
};

pub enum TestActor {
    Sender { receiver_id: Id },
    Receiver,
}
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Received(Vec<(Id, TestMsg)>);
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TestMsg(u64);

impl Actor for TestActor {
    type Msg = TestMsg;
    type State = Received;
    type Timer = ();
    type Random = ();
    type Storage = ();
    fn on_start(
        &self,
        _id: Id,
        _storage: &Option<Self::Storage>,
        o: &mut Out<Self>,
    ) -> Self::State {
        if let TestActor::Sender { receiver_id } = self {
            o.send(*receiver_id, TestMsg(42));
            o.send(*receiver_id, TestMsg(43));
        }
        Received(Vec::new())
    }

    fn on_msg(
        &self,
        _id: Id,
        received: &mut Cow<Self::State>,
        src: Id,
        msg: Self::Msg,
        _o: &mut Out<Self>,
    ) {
        received.to_mut().0.push((src, msg));
    }
}

fn model() -> ActorModel<OrlActor<TestActor>> {
    ActorModel::new((), ())
        .actor(OrlActor::with_default_timeout(TestActor::Sender {
            receiver_id: Id::from(1),
        }))
        .actor(OrlActor::with_default_timeout(TestActor::Receiver))
        .init_network(Network::new_unordered_duplicating([]))
        .lossy_network(LossyNetwork::Yes)
        .property(Expectation::Always, "no redelivery", |_, state| {
            let received = &state.actor_states()[1].wrapped_state().0;
            received.iter().filter(|(_, TestMsg(v))| *v == 42).count() < 2
                && received.iter().filter(|(_, TestMsg(v))| *v == 43).count() < 2
        })
        .property(Expectation::Always, "ordered", |_, state| {
            state.actor_states()[1]
                .wrapped_state()
                .0
                .iter()
                .map(|(_, TestMsg(v))| *v)
                .fold((true, 0), |(acc, last), next| (acc && last <= next, next))
                .0
        })
        // FIXME: convert to an eventually property once the liveness checker is complete
        .property(Expectation::Sometimes, "delivered", |_, state| {
            state.actor_states()[1].wrapped_state().0
                == vec![(Id::from(0), TestMsg(42)), (Id::from(0), TestMsg(43))]
        })
        .within_boundary(|_, state| state.network().len() < 4)
}

#[test]
fn messages_are_not_delivered_twice() {
    model()
        .checker()
        .spawn_bfs()
        .join()
        .assert_no_discovery("no redelivery")
        .unwrap();
}

#[test]
fn messages_are_delivered_in_order() {
    model()
        .checker()
        .spawn_bfs()
        .join()
        .assert_no_discovery("ordered")
        .unwrap();
}

#[test]
fn messages_are_eventually_delivered() {
    let checker = model().checker().spawn_bfs().join();
    checker
        .assert_discovery(
            "delivered",
            &[
                ActorModelAction::Deliver {
                    src: Id::new(0),
                    dst: Id::new(1),
                    msg: OrlMsg::Deliver(1, TestMsg(42)),
                },
                ActorModelAction::Deliver {
                    src: Id::new(0),
                    dst: Id::new(1),
                    msg: OrlMsg::Deliver(2, TestMsg(43)),
                },
            ],
        )
        .unwrap();
}
