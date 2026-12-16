// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 8b4df10e75d637d11016cbeb1aa83c7a9a1a8c21e34f308b47050dc7d478bf54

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
