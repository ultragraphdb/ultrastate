// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod check_emit;
mod cluster_schema;
mod core_list;
mod covering_emit;
mod domains;
mod explore_emit;
mod lemmas_emit;
mod reads_check;
mod rocq_reader;
mod rust_emit;
mod shape;
mod text_emit;

pub use check_emit::{emit_check_rs, plan_arm_cases, ArmCasePlan, CHUNK_SIZE, DEFAULT_ARM_BUDGET};
pub use cluster_schema::{
    ClusterProperty, ClusterSchema, HistoryElem, HistoryField, HistoryIndex, HistoryKind,
    IndexPred, ListElemShape, ListTypeEntry, ListTypeTable,
};
pub use core_list::{ClusterDirectives, CoreList, InstanceArg, SearchMode, StillMode};
pub use covering_emit::{
    check_covering_on_disk, emit_covering, write_covering_to_dir, CoveringFiles,
};
pub use domains::{
    to_pascal_case, to_snake_case, CoreDomains, FieldDomain, IntWidth, RustNames, SetWidth,
};
pub use explore_emit::emit_cluster_check_bin;
pub use lemmas_emit::{check_lemmas_on_disk, emit_lemmas, write_lemmas_to_dir};
pub use reads_check::{rocq_arm_reads, verify_reads};
pub use rocq_reader::{
    Arg, AstTerm, Binder, MatchBranch, PrintedCluster, PrintedDef, PrintedField, PrintedInductive,
    PrintedRecord, PrintedSpec, PrintedVariant, RocqReader, RocqTool,
};
pub use rust_emit::{
    emit_rust_crate, emit_rust_crate_with_sweep, EmittedCrate, ManifestMode, SweepDep,
};
pub use shape::{is_named_rocq_function, CoreShape, NAMED_ROCQ_FUNCTIONS};
pub use text_emit::{check_text_on_disk, emit_text_v, write_text_to_dir};
