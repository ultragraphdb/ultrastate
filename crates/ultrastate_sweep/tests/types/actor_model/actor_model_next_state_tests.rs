// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The state an action of an actor model leads to, and `None` for an action
//! the model does not offer.

use std::borrow::Cow;
use ultrastate_sweep::{Actor, ActorModel, ActorModelAction, Envelope, Id, Model, Network, Out};

/// Actor 0 sends 7 to actor 1 when it starts; an actor takes the message
/// it receives as its state.
#[derive(Clone)]
struct Echo;

impl Actor for Echo {
    type Msg = u8;
    type Timer = ();
    type State = u8;
    type Storage = ();
    type Random = ();

    fn on_start(&self, id: Id, _: &Option<()>, o: &mut Out<Self>) -> u8 {
        if id == Id::from(0) {
            o.send(Id::from(1), 7);
        }
        0
    }

    fn on_msg(&self, _: Id, state: &mut Cow<'_, u8>, _: Id, msg: u8, _: &mut Out<Self>) {
        *state.to_mut() = msg;
    }
}

type Action = ActorModelAction<u8, (), ()>;

fn model(network: Network<u8>) -> ActorModel<Echo> {
    ActorModel::new((), ())
        .actors([Echo, Echo])
        .init_network(network)
}

fn networks() -> [Network<u8>; 3] {
    [
        Network::new_ordered([]),
        Network::new_unordered_duplicating([]),
        Network::new_unordered_nonduplicating([]),
    ]
}

fn deliver(msg: u8) -> Action {
    ActorModelAction::Deliver {
        src: Id::from(0),
        dst: Id::from(1),
        msg,
    }
}

#[test]
fn delivers_a_message_in_flight() {
    for network in networks() {
        let model = model(network);
        let init = model.init_states().remove(0);
        let next = model.next_state(&init, deliver(7)).unwrap();
        assert_eq!(*next.actor_states()[1], 7);
    }
}

#[test]
fn delivers_or_drops_no_message_out_of_flight() {
    for network in networks() {
        let model = model(network);
        let init = model.init_states().remove(0);
        assert_eq!(model.next_state(&init, deliver(9)), None);
        let elsewhere = Envelope::new(Id::from(1), Id::from(0), 7);
        let drop = ActorModelAction::Drop(elsewhere);
        assert_eq!(model.next_state(&init, drop), None);
        let drop_other = ActorModelAction::Drop(Envelope::new(Id::from(0), Id::from(1), 9));
        assert_eq!(model.next_state(&init, drop_other), None);
    }
}

#[test]
fn drops_a_message_in_flight() {
    for network in networks() {
        let model = model(network);
        let init = model.init_states().remove(0);
        let drop = ActorModelAction::Drop(Envelope::new(Id::from(0), Id::from(1), 7));
        let next = model.next_state(&init, drop).unwrap();
        assert!(next.network().is_empty());
    }
}

#[test]
fn recovers_no_live_actor() {
    let model = model(Network::new_ordered([]));
    let init = model.init_states().remove(0);
    assert_eq!(
        model.next_state(&init, ActorModelAction::Recover(Id::from(0))),
        None
    );
    let crashed = model
        .next_state(&init, ActorModelAction::Crash(Id::from(0)))
        .unwrap();
    assert!(model
        .next_state(&crashed, ActorModelAction::Recover(Id::from(0)))
        .is_some());
}

#[test]
fn takes_no_action_of_an_actor_the_model_lacks() {
    let model = model(Network::new_ordered([]));
    let init = model.init_states().remove(0);
    let absent = Id::from(5);
    for action in [
        ActorModelAction::Timeout(absent, ()),
        ActorModelAction::Crash(absent),
        ActorModelAction::Recover(absent),
        ActorModelAction::SelectRandom {
            actor: absent,
            key: "key".to_owned(),
            random: (),
        },
    ] {
        assert_eq!(model.next_state(&init, action), None);
    }
}
