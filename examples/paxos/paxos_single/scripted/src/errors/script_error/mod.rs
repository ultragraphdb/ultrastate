// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `ScriptError`.

mod script_error_display;

use paxos_single::Event;
use ultrastate_tla::{LoadError, OracleError};

/// Why a scripted run cannot start or refuses a step. A refused step leaves the run's state as
/// it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScriptError {
    /// The model does not load.
    Load(LoadError),
    /// The oracle cannot be built on the model or cannot evaluate a step.
    Oracle(OracleError),
    /// No action of the state is the node taking the event: the node is no priest, or the event
    /// is a message not in `net`.
    NotAnAction {
        /// The node.
        node: i32,
        /// The event.
        event: Event,
    },
    /// The step changes no node and sends no message `net` lacks, so `Next` has no such step.
    Unchanged {
        /// The node.
        node: i32,
        /// The event.
        event: Event,
    },
    /// The generated `step` and the specification's `Step` disagree on the node taking the event.
    StepDisagrees {
        /// The node.
        node: i32,
        /// The event.
        event: Event,
        /// The generated result, through α.
        generated: String,
        /// `tla-rs`'s result.
        spec: String,
    },
    /// The next state, through α, is none of `tla-rs`'s successors under `Next`.
    NotASuccessor {
        /// The node.
        node: i32,
        /// The event.
        event: Event,
        /// The next state, through α, one value per variable.
        state: String,
    },
}

impl From<LoadError> for ScriptError {
    fn from(error: LoadError) -> Self {
        Self::Load(error)
    }
}

impl From<OracleError> for ScriptError {
    fn from(error: OracleError) -> Self {
        Self::Oracle(error)
    }
}
