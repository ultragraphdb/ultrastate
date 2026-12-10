// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Why a drawing does not match the file kept for it.

mod drawing_error_display;

use std::path::PathBuf;

/// Why [`check_drawing`](crate::check_drawing) failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrawingError {
    /// The drawing could not be written to `path`.
    Write {
        /// The file.
        path: PathBuf,
        /// The operating system's reason.
        reason: String,
    },
    /// The file at `path` could not be read.
    Read {
        /// The file.
        path: PathBuf,
        /// The operating system's reason.
        reason: String,
    },
    /// The file at `path` differs from the drawing, first at line `line`.
    Differs {
        /// The file.
        path: PathBuf,
        /// The first line that differs, from 1.
        line: usize,
        /// The line as drawn, with its end; `None` past the drawing's end.
        drawn: Option<String>,
        /// The line as the file has it, with its end; `None` past the file's end.
        kept: Option<String>,
    },
}
