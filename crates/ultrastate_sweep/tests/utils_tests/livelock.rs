// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A process that may spin for ever before it finishes, with its finishing
//! declared fair or not.

use ultrastate_sweep::{Fairness, Model, Property, Strength};

/// Trying, where `Spin` stays and `Finish` leads to done; with `wait`,
/// `Wait` leads to waiting, where `Resume` leads back and `Finish` is not
/// enabled.
pub const TRYING: u8 = 0;
pub const WAITING: u8 = 1;
pub const DONE: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    Spin,
    Wait,
    Resume,
    Finish,
}

/// The process; `finish` is the fairness of `Finish`, if any. With `wait`
/// and fairness of `Finish`, `Resume` is weakly fair too, so that a
/// behavior cannot stop for ever in waiting, where no other fair action is
/// enabled. Done is terminal.
#[derive(Clone, Copy, Debug)]
pub struct Livelock {
    pub finish: Option<Strength>,
    pub wait: bool,
}

impl Model for Livelock {
    type State = u8;
    type Action = Act;

    fn init_states(&self) -> Vec<u8> {
        vec![TRYING]
    }

    fn actions(&self, state: &u8, actions: &mut Vec<Act>) {
        match *state {
            TRYING if self.wait => actions.extend([Act::Spin, Act::Wait, Act::Finish]),
            TRYING => actions.extend([Act::Spin, Act::Finish]),
            WAITING => actions.push(Act::Resume),
            _ => {}
        }
    }

    fn next_state(&self, _: &u8, action: Act) -> Option<u8> {
        Some(match action {
            Act::Spin | Act::Resume => TRYING,
            Act::Wait => WAITING,
            Act::Finish => DONE,
        })
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        let Some(strength) = self.finish else {
            return Vec::new();
        };
        let mut classes = vec![Fairness::new(strength, "finish", 0, |_, _, a| {
            *a == Act::Finish
        })];
        if self.wait {
            classes.push(Fairness::weak("resume", 1, |_, _, a| *a == Act::Resume));
        }
        classes
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("done", |_, s| *s == DONE)]
    }
}
