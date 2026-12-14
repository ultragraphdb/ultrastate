// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod gen_error_display;
mod gen_error_error;
mod gen_error_from;

use std::path::{Path, PathBuf};

use ultrastate_tla::{LoadError, Location, ObligationError, SubsetError};

/// Why the generator stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenError {
    /// The command line is wrong: what is wrong, with the usage.
    Usage(String),
    /// The model could not be loaded.
    Load(LoadError),
    /// The model's types are outside `TLA-core`.
    Subset(SubsetError),
    /// An obligation of the model fails, or cannot be checked: the generated code's fallbacks
    /// would not be unreachable.
    Obligations(ObligationError),
    /// A construct the printer does not translate, and where it stands.
    Unsupported {
        /// The construct.
        construct: String,
        /// Where it stands; `None` when it is missing rather than written.
        location: Option<Location>,
    },
    /// An integer expression whose values may leave `i32`, or a `%` or `\div` whose divisor may
    /// be zero or negative, and where it stands.
    Range {
        /// What leaves the range.
        what: String,
        /// Where it stands.
        location: Option<Location>,
    },
    /// `tla-rs` could not evaluate what the generator needs: what, and its message.
    Evaluation {
        /// What was evaluated.
        what: String,
        /// `tla-rs`'s message.
        message: String,
    },
    /// The crate's `Cargo.toml` or a file under its `src/` lacks the generated-code header: the
    /// generator never replaces or deletes a file it did not write.
    NotGenerated(PathBuf),
    /// Reading or writing a file failed.
    Io {
        /// The file or folder.
        path: PathBuf,
        /// The system's message.
        message: String,
    },
    /// `rustfmt` failed: its message.
    Rustfmt(String),
    /// A release object references a panic helper: the object and the helpers it names.
    PanicPath {
        /// The object file.
        object: PathBuf,
        /// The panic helpers it references.
        helpers: Vec<String>,
    },
    /// An invariant of the generator broke: a fault of the generator, not of the specification.
    Internal(String),
}

impl GenError {
    /// The refusal of `construct`, written at `location`.
    pub(crate) fn unsupported(construct: impl Into<String>, location: Option<Location>) -> Self {
        Self::Unsupported {
            construct: construct.into(),
            location,
        }
    }

    /// The failure `error` on `path`.
    pub(crate) fn io(path: &Path, error: &std::io::Error) -> Self {
        Self::Io {
            path: path.to_path_buf(),
            message: error.to_string(),
        }
    }
}
