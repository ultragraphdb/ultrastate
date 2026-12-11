// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An ordered reliable link over a lossy duplicating network; a link that
//! numbers a message it resends anew found to deliver it twice.

use std::borrow::Cow;
use ultrastate_sweep::{
    Actor, ActorModel, ActorModelAction, Command, Envelope, Expectation, Id, LossyNetwork, Model,
    Network, OrlActor, OrlMsg, OrlState, OrlTimer, Out,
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

/// The link's state around a test actor's.
type LinkState = OrlState<TestMsg, Received, ()>;

/// What a link resends is numbered this much higher by [`Renumbering`].
const RENUMBERED: u64 = 10;

/// A link with a deliberate bug: a message it resends is numbered anew, so
/// that its receiver cannot tell the copy from a new message.
struct Renumbering(OrlActor<TestActor>);

impl Actor for Renumbering {
    type Msg = OrlMsg<TestMsg>;
    type State = LinkState;
    type Timer = OrlTimer<()>;
    type Random = ();
    type Storage = <OrlActor<TestActor> as Actor>::Storage;

    fn on_start(&self, id: Id, storage: &Option<Self::Storage>, o: &mut Out<Self>) -> LinkState {
        let mut link = Out::new();
        let state = self.0.on_start(id, storage, &mut link);
        o.append(&mut link);
        state
    }

    fn on_msg(
        &self,
        id: Id,
        state: &mut Cow<'_, LinkState>,
        src: Id,
        msg: Self::Msg,
        o: &mut Out<Self>,
    ) {
        let mut link = Out::new();
        self.0.on_msg(id, state, src, msg, &mut link);
        o.append(&mut link);
    }

    fn on_timeout(
        &self,
        id: Id,
        state: &mut Cow<'_, LinkState>,
        timer: &Self::Timer,
        o: &mut Out<Self>,
    ) {
        let mut link = Out::<OrlActor<TestActor>>::new();
        self.0.on_timeout(id, state, timer, &mut link);
        let mut renumbered: Out<Self> = link
            .into_iter()
            .map(|command| match command {
                Command::Send(dst, OrlMsg::Deliver(seq, msg)) => {
                    Command::Send(dst, OrlMsg::Deliver(seq + RENUMBERED, msg))
                }
                unchanged @ (Command::Send(_, OrlMsg::Ack(_))
                | Command::CancelTimer(_)
                | Command::SetTimer(_, _)
                | Command::ChooseRandom(_, _)
                | Command::Save(_)) => unchanged,
            })
            .collect();
        o.append(&mut renumbered);
    }
}

fn model() -> ActorModel<OrlActor<TestActor>> {
    model_of(OrlActor::with_default_timeout)
}

/// A sender and a receiver, each a test actor in `link`.
fn model_of<A>(link: fn(TestActor) -> A) -> ActorModel<A>
where
    A: Actor<Msg = OrlMsg<TestMsg>, State = LinkState>,
    A::Timer: Ord,
{
    ActorModel::new((), ())
        .actor(link(TestActor::Sender {
            receiver_id: Id::from(1),
        }))
        .actor(link(TestActor::Receiver))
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

#[test]
fn a_link_that_numbers_a_resend_anew_is_found_to_deliver_twice() {
    let checker = model_of(|actor| Renumbering(OrlActor::with_default_timeout(actor)))
        .checker()
        .spawn_bfs()
        .join();
    let (sender, receiver) = (Id::new(0), Id::new(1));
    let deliver = |seq, value| ActorModelAction::Deliver {
        src: sender,
        dst: receiver,
        msg: OrlMsg::Deliver(seq, TestMsg(value)),
    };
    let drop = |src, dst, msg| ActorModelAction::Drop(Envelope::new(src, dst, msg));
    // The shortest within the network's bound of three messages: the second
    // message delivered, the network emptied, both resent under new
    // numbers, and the second one's copy delivered again.
    let shortest = [
        drop(sender, receiver, OrlMsg::Deliver(1, TestMsg(42))),
        deliver(2, 43),
        drop(sender, receiver, OrlMsg::Deliver(2, TestMsg(43))),
        drop(receiver, sender, OrlMsg::Ack(2)),
        ActorModelAction::Timeout(sender, OrlTimer::Network),
        deliver(2 + RENUMBERED, 43),
    ];
    let found = checker.discovery("no redelivery").unwrap();
    assert_eq!(found.into_actions(), shortest);
    checker
        .assert_discovery("no redelivery", &shortest)
        .unwrap();
}
