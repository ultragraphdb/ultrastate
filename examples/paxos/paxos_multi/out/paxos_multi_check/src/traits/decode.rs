// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 8b7749f2f6ec46b723ce1aae07b0a86c7fe423b7bed6705dfb4791e90768f099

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

    /// Whether decoding `value` gives `self`.
    ///
    /// # Errors
    /// The [`DecodeError`] of decoding `value`.
    fn decoded_from(&self, value: &Value) -> Result<bool, DecodeError>
    where
        Self: PartialEq,
    {
        Ok(Self::decode(value)? == *self)
    }
}
