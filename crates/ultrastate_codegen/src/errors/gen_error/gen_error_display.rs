// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use ultrastate_tla::Location;

use crate::GenError;

impl fmt::Display for GenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(f, "{message}"),
            Self::Load(error) => write!(f, "{error}"),
            Self::Subset(error) => write!(f, "{error}"),
            Self::Obligations(error) => write!(f, "an obligation fails: {error}"),
            Self::Unsupported {
                construct,
                location,
            } => write_at(
                f,
                location.as_ref(),
                &format!("not translated: {construct}"),
            ),
            Self::Range { what, location } => write_at(f, location.as_ref(), what),
            Self::Evaluation { what, message } => {
                write!(f, "tla-rs could not evaluate {what}: {message}")
            }
            Self::NotGenerated(path) => write!(
                f,
                "{} is not generated: move it out of the crate's folder before generating",
                path.display()
            ),
            Self::Io { path, message } => write!(f, "{}: {message}", path.display()),
            Self::Rustfmt(message) => write!(f, "{message}"),
            Self::PanicPath { object, helpers } => write!(
                f,
                "{} references panic helpers: {}",
                object.display(),
                helpers.join(", ")
            ),
            Self::Internal(message) => write!(f, "a fault of the generator: {message}"),
        }
    }
}

/// `message`, after `location` when there is one.
fn write_at(f: &mut fmt::Formatter<'_>, location: Option<&Location>, message: &str) -> fmt::Result {
    match location {
        Some(location) => write!(f, "{location}: {message}"),
        None => write!(f, "{message}"),
    }
}
