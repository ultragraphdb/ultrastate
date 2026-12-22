// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::Translation;
use crate::RocqError;
use crate::types::generated_file::GeneratedFile;
use crate::types::{exec_file, proof_files, spec_file};

impl Translation {
    /// The files of the folder `out/`, in the order in which Rocq compiles them.
    ///
    /// # Errors
    /// A [`RocqError`] for a value without a Rocq text, and for a file in `hand/` that names no
    /// lemma.
    pub fn files(&self) -> Result<Vec<GeneratedFile>, RocqError> {
        let mut files = vec![
            GeneratedFile::new("Spec.v", self.spec()?),
            GeneratedFile::new("Exec.v", self.exec()?),
        ];
        files.extend(proof_files::files(self)?);
        Ok(files)
    }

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
