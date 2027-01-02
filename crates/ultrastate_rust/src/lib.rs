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
    check_covering_on_disk, check_lemmas_on_disk, check_text_on_disk, emit_check_rs,
    emit_cluster_check_bin, emit_covering, emit_lemmas, emit_rust_crate,
    emit_rust_crate_with_sweep, emit_text_v, is_named_rocq_function, plan_arm_cases,
    rocq_arm_reads, to_pascal_case, to_snake_case, verify_reads, write_covering_to_dir,
    write_lemmas_to_dir, write_text_to_dir, Arg, ArmCasePlan, AstTerm, Binder, ClusterDirectives,
    ClusterProperty, ClusterSchema, CoreDomains, CoreList, CoreShape, CoveringFiles, EmittedCrate,
    FieldDomain, HistoryElem, HistoryField, HistoryIndex, HistoryKind, IndexPred, InstanceArg,
    IntWidth, ListElemShape, ListTypeEntry, ListTypeTable, ManifestMode, MatchBranch,
    PrintedCluster, PrintedDef, PrintedField, PrintedInductive, PrintedRecord, PrintedSpec,
    PrintedVariant, RocqReader, RocqTool, RustNames, SearchMode, SetWidth, StillMode, SweepDep,
    CHUNK_SIZE, DEFAULT_ARM_BUDGET, NAMED_ROCQ_FUNCTIONS,
};
