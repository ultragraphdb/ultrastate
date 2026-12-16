// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The message of a `ScriptError`.

use std::fmt;

use crate::ScriptError;

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(error) => write!(f, "the model does not load: {error}"),
            Self::Oracle(error) => write!(f, "the oracle failed: {error}"),
            Self::NotAnAction { node, event } => {
                write!(f, "node {node} taking {event:?} is no action of the state")
            }
            Self::Unchanged { node, event } => {
                write!(f, "node {node} taking {event:?} changes nothing")
            }
            Self::StepDisagrees {
                node,
                event,
                generated,
                spec,
            } => write!(
                f,
                "step and Step disagree on node {node} taking {event:?}\ngenerated: \
                 {generated}\ntla-rs: {spec}"
            ),
            Self::NotASuccessor { node, event, state } => write!(
                f,
                "node {node} taking {event:?} reaches {state}, which is no successor under Next"
            ),
        }
    }
}

impl std::error::Error for ScriptError {}
