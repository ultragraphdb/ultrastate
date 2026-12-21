// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::LoadError;

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(message) => write!(f, "tla-rs could not load the specification: {message}"),
            Self::Bind(message) => write!(f, "tla-rs could not bind the constants: {message}"),
            Self::Paths(message) => {
                write!(f, "the specification's folders are not known: {message}")
            }
            Self::Sizes { file, message } => write!(f, "the sizes of {file}: {message}"),
            Self::SecondModel { held, requested } => write!(
                f,
                "the process holds the model {held}; {requested} needs a process of its own"
            ),
            Self::Changed(model) => write!(
                f,
                "the files of the model {model} changed after it loaded; the reload needs a process of its own"
            ),
        }
    }
}

impl std::error::Error for LoadError {}
