// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::Violation;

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
