// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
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
