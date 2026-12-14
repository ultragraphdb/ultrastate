// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 11:22:07 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 607914a273f0, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 a90fb041cdf1c9f8b4b6bbd3780f9d9e76f60edf23e918b35bdc1b385017f15f

//! The message of a `CheckError`.

use std::fmt;

use crate::CheckError;

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(f, "{message}\n{}", crate::CheckArgs::USAGE),
            Self::Load(error) => write!(f, "the model does not load: {error}"),
            Self::Oracle(error) => write!(f, "the oracle cannot be built: {error}"),
            Self::Obligations(error) => {
                write!(f, "the obligations' pairs cannot be visited: {error}")
            }
            Self::Variables { expected, found } => write!(
                f,
                "the model's variables are {}, the generated cluster's {}",
                found.join(", "),
                expected.join(", ")
            ),
        }
    }
}

impl std::error::Error for CheckError {}
