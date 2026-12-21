// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::path::Path;

/// Why a file cannot be read or written, or what it holds cannot give the value asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReceiptError {
    /// The file system refused to read or write `path`.
    Io {
        /// The file.
        path: String,
        /// The operating system's message.
        message: String,
    },
    /// A file holds what the comparison cannot read, or names what the checkout lacks; the
    /// sentence says which.
    Invalid(String),
}

impl ReceiptError {
    /// The error of an operation on `path` that the file system refused.
    #[must_use]
    pub fn io(path: &Path, error: &std::io::Error) -> Self {
        Self::Io {
            path: path.display().to_string(),
            message: error.to_string(),
        }
    }

    /// The error that the sentence `why` describes.
    #[must_use]
    pub fn invalid(why: impl Into<String>) -> Self {
        Self::Invalid(why.into())
    }
}

impl Display for ReceiptError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, message } => write!(f, "{path}: {message}"),
            Self::Invalid(why) => write!(f, "{why}"),
        }
    }
}

impl Error for ReceiptError {}
