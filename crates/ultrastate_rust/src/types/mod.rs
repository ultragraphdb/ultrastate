// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod check_emit;
mod core_list;
mod domains;
mod lemmas_emit;
mod reads_check;
mod rocq_reader;
mod rust_emit;
mod shape;

pub use check_emit::{emit_check_rs, plan_arm_cases, ArmCasePlan, CHUNK_SIZE, DEFAULT_ARM_BUDGET};
pub use core_list::{CoreList, InstanceArg};
pub use domains::{
    to_pascal_case, to_snake_case, CoreDomains, FieldDomain, IntWidth, RustNames, SetWidth,
};
pub use lemmas_emit::{check_lemmas_on_disk, emit_lemmas, write_lemmas_to_dir};
pub use reads_check::{rocq_arm_reads, verify_reads};
pub use rocq_reader::{
    Arg, AstTerm, Binder, MatchBranch, PrintedDef, PrintedField, PrintedInductive, PrintedRecord,
    PrintedSpec, PrintedVariant, RocqReader, RocqTool,
};
pub use rust_emit::{emit_rust_crate, EmittedCrate, ManifestMode};
pub use shape::{is_named_rocq_function, CoreShape, NAMED_ROCQ_FUNCTIONS};
