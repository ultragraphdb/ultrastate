// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:47:30 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/spec/RaftServer.tla
// Inputs:     sha256 7a4bc257716eec3bf1da0e03e67465dc31589a402b74ebbb5426e540c65f7740
// Commit:     6eb8b1d88552 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/spec examples/raft/spec/MCRaftCluster.cfg examples/raft/out
// Content:    sha256 a169d7126bbbeb6a813c9a30e5aa32c17f5a3ba4928224f6f445236a71f49786

//! α of `IndexTermValueSet` (RaftCluster.tla:42): the set of its elements.

use raft::IndexTermValueSet;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for IndexTermValueSet {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        let elements = self
            .iter()
            .map(|(x0, x1, x2)| -> Result<Value, OracleError> {
                Ok(Value::tuple(vec![
                    x0.alpha(oracle)?,
                    x1.alpha(oracle)?,
                    x2.alpha(oracle)?,
                ]))
            })
            .collect::<Result<Vec<_>, _>>()?;
        oracle.set(elements)
    }
}
