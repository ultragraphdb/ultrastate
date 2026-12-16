// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 e5fd1d020da57592483c147f1aaba67f558776701cf7f4f55d4ff04c47a2c866

//! The type `CheckMode`.

/// What a run checks: one check, or, for a receipt, all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CheckMode {
    /// The exploration alone, with the invariants the core translates.
    Plain,
    /// Step agreement: each distinct pair of node and event applied, against `Step`.
    Steps,
    /// Successor sets: each expanded state's successors, against `Next`.
    Edges,
    /// Step agreement on each pair the obligations admit, without an exploration.
    ObligationSteps,
    /// α on its own, without an exploration: equality with `InitNode`, and injectivity over
    /// every value of each type of at most 2^16 values.
    Alpha,
    /// Every check that establishes a claim of the receipt, each run in full.
    Receipt,
}

impl CheckMode {
    /// The mode named `name`: `plain`, `steps`, `edges`, `obligation_steps`, `alpha` or
    /// `receipt`.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "plain" => Some(Self::Plain),
            "steps" => Some(Self::Steps),
            "edges" => Some(Self::Edges),
            "obligation_steps" => Some(Self::ObligationSteps),
            "alpha" => Some(Self::Alpha),
            "receipt" => Some(Self::Receipt),
            _ => None,
        }
    }

    /// The mode's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Steps => "steps",
            Self::Edges => "edges",
            Self::ObligationSteps => "obligation_steps",
            Self::Alpha => "alpha",
            Self::Receipt => "receipt",
        }
    }
}
