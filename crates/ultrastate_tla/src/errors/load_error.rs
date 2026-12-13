// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

/// Why a specification or model could not be loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    /// `tla-rs` could not read, parse or resolve the module or its configuration: its message.
    Load(String),
    /// The configuration does not bind the constants as `tla-rs` requires: its message.
    Bind(String),
    /// The process already holds another model: `tla-rs` orders strings for the whole process.
    SecondModel {
        /// The model the process holds, as its root module and configuration.
        held: String,
        /// The model that was refused.
        requested: String,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(message) => write!(f, "tla-rs could not load the specification: {message}"),
            Self::Bind(message) => write!(f, "tla-rs could not bind the constants: {message}"),
            Self::SecondModel { held, requested } => write!(
                f,
                "the process holds the model {held}; {requested} needs a process of its own"
            ),
        }
    }
}

impl std::error::Error for LoadError {}
