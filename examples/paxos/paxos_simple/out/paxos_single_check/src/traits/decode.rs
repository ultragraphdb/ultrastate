// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 06:26:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 5f58f20cbbf8, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 905f9b01116e3fdf272e7dbf6d2087ad18c8e56ae5c3ea03d047834032ffcdbd

//! The trait `Decode`.

use ultrastate_tla::Value;

use crate::DecodeError;

/// The inverse of α: the value of the generated core whose α is a `tla-rs` value. A struct is
/// built through its checked constructor, so a field outside its set is refused as the core
/// refuses it; a union's fields are those of its Rust variant, whose integers the stored type
/// bounds.
pub trait Decode: Sized {
    /// The value whose α is `value`.
    ///
    /// # Errors
    /// [`DecodeError`] when `value` has another shape, a tag or string the type lacks, an
    /// integer outside its stored type, or field values, items or elements the type's
    /// constructor refuses.
    fn decode(value: &Value) -> Result<Self, DecodeError>;
}
