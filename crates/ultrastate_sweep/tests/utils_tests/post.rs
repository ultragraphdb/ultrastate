// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A process and the messages ever sent, with random rules: a model in which a state with more
//! messages covers one with fewer.

use ultrastate_sweep::{Covering, Model, Prng, Property};

/// The levels of the process.
const LEVELS: u8 = 6;
/// The messages there are.
const MESSAGES: u8 = 6;

/// How the model breaks a condition of [`Covering`], if it does.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Flaw {
    None,
    /// The process takes no message while message 0 has not been sent and message 1 has.
    StepReadsTheMessages,
    /// A state is said to cover every other of its level.
    OrderIgnoresTheMessages,
    /// The property that needs a message is said to be preserved.
    PreservedIsWrong,
    /// The control leaves out whether the process ever passed level 3.
    ControlLeavesOutTheHistory,
}

/// The process: its level, whether it ever was at level 3, and the messages ever sent, as bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sent {
    pub level: u8,
    pub passed: bool,
    pub messages: u8,
}

/// What a step does: the level it leads to and the message it sends, if one.
type Rule = (u8, Option<u8>);

pub struct Post {
    pub flaw: Flaw,
    /// Whether a state's rank is the number of its messages.
    pub ranked: bool,
    /// What the process does by itself at each level.
    pub alone: Vec<Rule>,
    /// What it does at each level with each message.
    pub with: Vec<Rule>,
}

impl Post {
    /// The rules that `seed` gives.
    pub fn new(seed: u64, flaw: Flaw) -> Self {
        let mut random = Prng::new(seed);
        let mut rules = |count: u8| -> Vec<Rule> {
            (0..count)
                .map(|_| {
                    let level = random.below(u64::from(LEVELS)) as u8;
                    let message = random.below(u64::from(MESSAGES) * 2) as u8;
                    (level, (message < MESSAGES).then_some(message))
                })
                .collect()
        };
        Self {
            flaw,
            ranked: true,
            alone: rules(LEVELS),
            with: rules(LEVELS * MESSAGES),
        }
    }
}

impl Model for Post {
    type State = Sent;
    /// A step alone, or with a message.
    type Action = Option<u8>;

    fn init_states(&self) -> Vec<Sent> {
        vec![Sent {
            level: 0,
            passed: false,
            messages: 0,
        }]
    }

    fn actions(&self, state: &Sent, actions: &mut Vec<Option<u8>>) {
        actions.push(None);
        let peeks = self.flaw == Flaw::StepReadsTheMessages;
        if !(peeks && state.messages & 0b11 == 0b10) {
            actions.extend(
                (0..MESSAGES)
                    .filter(|m| state.messages >> m & 1 == 1)
                    .map(Some),
            );
        }
    }

    fn next_state(&self, last: &Sent, action: Option<u8>) -> Option<Sent> {
        let (level, sends) = match action {
            None => self.alone[usize::from(last.level)],
            Some(m) => self.with[usize::from(last.level * MESSAGES + m)],
        };
        let next = Sent {
            level,
            passed: last.passed || level == 3,
            messages: last.messages | sends.map_or(0, |m| 1 << m),
        };
        (next != *last).then_some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("never at 5", |_, s: &Sent| s.level != 5),
            Property::always("3 before 4", |_, s: &Sent| s.level != 4 || s.passed),
            Property::always("2 and 3 not both sent", |_, s: &Sent| {
                s.messages & 0b1100 != 0b1100
            }),
            Property::always("at 2 only once 4 is sent", |_, s: &Sent| {
                s.level != 2 || s.messages & 0b1_0000 != 0
            }),
        ]
    }
}

impl Covering for Post {
    type Control = (u8, bool);

    fn control(&self, state: &Sent) -> (u8, bool) {
        let forgets = self.flaw == Flaw::ControlLeavesOutTheHistory;
        (state.level, state.passed && !forgets)
    }

    fn covers(&self, covering: &Sent, covered: &Sent) -> bool {
        self.flaw == Flaw::OrderIgnoresTheMessages || covered.messages & !covering.messages == 0
    }

    fn rank(&self, state: &Sent) -> usize {
        if self.ranked {
            state.messages.count_ones() as usize
        } else {
            0
        }
    }

    fn preserved(&self) -> Vec<&'static str> {
        let mut names = vec!["never at 5", "3 before 4", "2 and 3 not both sent"];
        if self.flaw == Flaw::PreservedIsWrong {
            names.push("at 2 only once 4 is sent");
        }
        names
    }
}
