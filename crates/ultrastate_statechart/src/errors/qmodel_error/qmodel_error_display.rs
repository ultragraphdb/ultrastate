// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A QModel error written out.

use crate::QModelError;
use core::fmt;

impl fmt::Display for QModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QModelError::NotAName { name } => write!(f, "`{name}` is no name of the QModel format"),
            QModelError::CatchAll => f.write_str(
                "`CATCH_ALL` is the QModel format's trigger of any signal, and no signal's name",
            ),
        }
    }
}

impl std::error::Error for QModelError {}
