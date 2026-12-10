// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A drawing error written out, with how to write the drawing again.

use crate::DrawingError;
use core::fmt;

impl fmt::Display for DrawingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DrawingError::Write { path, reason } => write!(f, "{}: {reason}", path.display()),
            DrawingError::Read { path, reason } => write!(
                f,
                "{}: {reason}; ULTRASTATE_REDRAW=1 writes the drawing",
                path.display()
            ),
            DrawingError::Differs {
                path,
                line,
                drawn,
                kept,
            } => write!(
                f,
                "{} is not the drawing; its line {line} differs:\n  drawn: {drawn:?}\n  kept:  {kept:?}\nULTRASTATE_REDRAW=1 writes the drawing, to be reviewed with the declaration",
                path.display()
            ),
        }
    }
}

impl std::error::Error for DrawingError {}
