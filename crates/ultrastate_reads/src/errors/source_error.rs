// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Why the reads of a core's `step` cannot be told from its source.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceError {
    /// The file does not parse as Rust.
    Syntax {
        /// The file.
        file: String,
        /// The parser's message.
        message: String,
    },
    /// The file holds a construct that the analysis rests on being absent.
    Forbidden {
        /// The file.
        file: String,
        /// The construct.
        what: String,
    },
    /// `step`, or the type `Node`, is missing or not of the form the generator prints.
    Shape(String),
}

impl Display for SourceError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { file, message } => write!(f, "{file} does not parse: {message}"),
            Self::Forbidden { file, what } => write!(f, "{file} holds {what}"),
            Self::Shape(what) => write!(f, "{what}"),
        }
    }
}

impl Error for SourceError {}
