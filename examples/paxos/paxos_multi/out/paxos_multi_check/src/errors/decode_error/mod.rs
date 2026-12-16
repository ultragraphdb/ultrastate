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
// Content:    sha256 aa397f5f80d9010b6a89de4924c14510af7653c1754d1f18a9a11a7dbfc80c94

//! The type `DecodeError`.

mod decode_error_display;

use ultrastate_tla::Value;

/// A `tla-rs` value that is α of no value of a generated type: the type, the value, and what
/// is wrong with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodeError {
    ty: String,
    value: String,
    why: String,
}

impl DecodeError {
    /// `value` refused as a value of `ty`, for the reason `why`.
    #[must_use]
    pub fn new(ty: &str, value: &Value, why: &str) -> Self {
        Self {
            ty: ty.to_owned(),
            value: value.to_string(),
            why: why.to_owned(),
        }
    }

    /// The type, as Rust names it.
    #[must_use]
    pub fn ty(&self) -> &str {
        &self.ty
    }

    /// The value, as `tla-rs` prints it.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// What is wrong with the value.
    #[must_use]
    pub fn why(&self) -> &str {
        &self.why
    }
}
