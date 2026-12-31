// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Generates `no_std`, zero-allocation Rust cores, single-crate case emitters, and `UltraStep`
//! lemma files from Rocq-printed `Spec.v` specifications.

#![forbid(unsafe_code)]

mod errors;
mod types;

pub use errors::RustGenError;
pub use types::{
    check_lemmas_on_disk, emit_check_rs, emit_lemmas, emit_rust_crate, is_named_rocq_function,
    plan_arm_cases, rocq_arm_reads, to_pascal_case, to_snake_case, verify_reads,
    write_lemmas_to_dir, Arg, ArmCasePlan, AstTerm, Binder, CoreDomains, CoreList, CoreShape,
    EmittedCrate, FieldDomain, InstanceArg, IntWidth, ManifestMode, MatchBranch, PrintedDef,
    PrintedField, PrintedInductive, PrintedRecord, PrintedSpec, PrintedVariant, RocqReader,
    RocqTool, RustNames, SetWidth, CHUNK_SIZE, DEFAULT_ARM_BUDGET, NAMED_ROCQ_FUNCTIONS,
};
