// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! An actor's commands applied to the model's state: timers cancelled,
//! random choices withdrawn, storage saved and restored on recovery.

use std::borrow::Cow;
use ultrastate_sweep::Out;
use ultrastate_sweep::{
    model_timeout, Actor, ActorModel, ActorModelAction, Expectation, Id, Model,
};

/// An actor that sets two timers and offers a choice; the first timer
/// cancels the second and withdraws the choice, saving its count.
#[derive(Clone)]
struct Tidy;

impl Actor for Tidy {
    type Msg = ();
    type State = u8;
    type Timer = u8;
    type Random = char;
    type Storage = u8;

    fn on_start(&self, _id: Id, storage: &Option<u8>, o: &mut Out<Self>) -> u8 {
        o.set_timer(1, model_timeout());
        o.set_timer(2, model_timeout());
        o.choose_random("pick", vec!['a', 'b']);
        storage.unwrap_or(0)
    }

    fn on_timeout(&self, _id: Id, state: &mut Cow<'_, u8>, timer: &u8, o: &mut Out<Self>) {
        if *timer == 1 && **state < 2 {
            *state.to_mut() += 1;
            o.cancel_timer(2);
            o.remove_random("pick");
            o.save(**state);
        }
    }

    fn on_random(&self, _id: Id, state: &mut Cow<'_, u8>, _random: &char, _o: &mut Out<Self>) {
        *state.to_mut() += 10;
    }
}

fn model() -> ActorModel<Tidy> {
    ActorModel::new((), ())
        .actor(Tidy)
        .max_crashes(1)
        .property(Expectation::Sometimes, "restored", |_, state| {
            state.crashed() == [false]
                && *state.actor_states()[0] > 0
                && state.actor_storages()[0].is_some()
        })
        .property(Expectation::Always, "choice withdrawn", |_, state| {
            *state.actor_states()[0] < 10 || state.random_choices()[0].map().is_empty()
        })
}

#[test]
fn commands_change_timers_choices_and_storage() {
    let checker = model().checker().spawn_bfs().join();
    let _receipt = checker.assert_properties().unwrap();
    let model = model();
    let init = model.init_states().remove(0);
    assert_eq!(init.timers_set()[0].iter().count(), 2);
    assert_eq!(init.random_choices()[0].map()["pick"], vec!['a', 'b']);
    let after = model
        .next_state(&init, ActorModelAction::Timeout(Id::from(0_usize), 1))
        .unwrap();
    assert_eq!(after.timers_set()[0].iter().count(), 0);
    assert!(after.random_choices()[0].map().is_empty());
    assert_eq!(after.actor_storages()[0], Some(1));
    // A crash keeps the storage; the recovery restores the count from it.
    let crashed = model
        .next_state(&after, ActorModelAction::Crash(Id::from(0_usize)))
        .unwrap();
    assert_eq!(crashed.crashed(), &[true]);
    let recovered = model
        .next_state(&crashed, ActorModelAction::Recover(Id::from(0_usize)))
        .unwrap();
    assert_eq!(*recovered.actor_states()[0], 1);
    assert_eq!(model.cfg(), &());
    assert_eq!(model.actor_list().len(), 1);
}

#[test]
#[should_panic(expected = "Property with name 'restored' already exists")]
fn a_property_name_is_given_once() {
    let _model = model().property(Expectation::Always, "restored", |_, _| true);
}
