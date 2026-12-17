// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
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
