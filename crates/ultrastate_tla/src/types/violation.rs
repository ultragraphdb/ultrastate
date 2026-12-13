// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

/// How a step or an operator breaks its obligation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Violation {
    /// The evaluation failed, as a `CHOOSE` without a witness or a function applied outside its
    /// domain: `tla-rs`'s message.
    Evaluation(String),
    /// The step's value is not a record `[node |-> s2, out |-> m]` with a sequence `m`: the value.
    NotAStepResult(String),
    /// The next node is not in `Node`: why not.
    NodeOutside(String),
    /// The step sends more messages than the outbox holds.
    TooManyMessages {
        /// The messages sent.
        sent: usize,
        /// The outbox's capacity.
        capacity: usize,
    },
    /// A message sent is not in `Message`.
    MessageOutside {
        /// Its position in the outbox, from 1.
        position: usize,
        /// The message.
        message: String,
    },
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Evaluation(message) => write!(f, "the evaluation fails: {message}"),
            Self::NotAStepResult(value) => {
                write!(f, "the value {value} is not [node |-> s2, out |-> m]")
            }
            Self::NodeOutside(why) => write!(f, "the next node leaves Node: {why}"),
            Self::TooManyMessages { sent, capacity } => {
                write!(f, "{sent} messages sent; the outbox holds {capacity}")
            }
            Self::MessageOutside { position, message } => {
                write!(f, "message {position}, {message}, is not in Message")
            }
        }
    }
}
