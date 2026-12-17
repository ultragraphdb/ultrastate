// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:52:18 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 d03c44a552236da96cf9460363db172a34d543667d1f0b27b7e4d24eb49dd1bd

//! The type `CheckError`.

mod check_error_display;

use ultrastate_tla::{LoadError, ObligationError, OracleError};

/// Why a check cannot run. A check that runs and finds a disagreement reports it in its
/// [`CheckReport`](crate::CheckReport) instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckError {
    /// The command line is not one the checks take: what is wrong.
    Usage(String),
    /// The model does not load.
    Load(LoadError),
    /// The oracle cannot be built on the model.
    Oracle(OracleError),
    /// The obligations of the model cannot be read, or an arm fits none of their checks.
    Obligations(ObligationError),
    /// The model's variables are not those of the generated cluster.
    Variables {
        /// The generated cluster's variables.
        expected: Vec<String>,
        /// The model's variables.
        found: Vec<String>,
    },
    /// The list of the errors the checks refuse is not the one this crate was generated with.
    Refused {
        /// The list given.
        file: String,
        /// Its SHA-256.
        found: String,
    },
}

impl From<LoadError> for CheckError {
    fn from(error: LoadError) -> Self {
        Self::Load(error)
    }
}

impl From<ObligationError> for CheckError {
    fn from(error: ObligationError) -> Self {
        Self::Obligations(error)
    }
}

impl From<OracleError> for CheckError {
    fn from(error: OracleError) -> Self {
        Self::Oracle(error)
    }
}
