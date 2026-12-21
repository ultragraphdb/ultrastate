// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::Translation;
use crate::RocqError;
use crate::types::{exec_file, spec_file};

impl Translation {
    /// The text of `Spec.v`: the specification.
    ///
    /// # Errors
    /// A [`RocqError`] for a value without a Rocq text.
    pub fn spec(&self) -> Result<String, RocqError> {
        spec_file::text(self)
    }

    /// The text of `Exec.v`: the specification computed, and the proofs that it is the same.
    ///
    /// # Errors
    /// A [`RocqError`] for a value without a Rocq text.
    pub fn exec(&self) -> Result<String, RocqError> {
        exec_file::text(self)
    }
}
