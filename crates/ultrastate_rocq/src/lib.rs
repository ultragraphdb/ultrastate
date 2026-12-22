// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Translates a specification in TLA+ into Rocq: `Spec.v`, which states it as the propositions
//! and programs that the proof is about, and `Exec.v`, which computes its states.

mod errors;
mod types;

pub use errors::RocqError;
pub use types::cases::{CaseCounts, CaseLimits, Cases};
pub use types::generated_file::GeneratedFile;
pub use types::generated_folder::GeneratedFolder;
pub use types::proof_text::ProofText;
pub use types::translation::Translation;
