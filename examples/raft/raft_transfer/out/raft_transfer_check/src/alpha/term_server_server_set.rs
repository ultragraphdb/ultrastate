// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 f83ebc84cc243bc765c16c06da9a7797b4aa355ad767084d12cf998c36836e0f

//! α of `TermServerServerSet` (RaftTransferCluster.tla:28): the set of its elements.

use raft_transfer::TermServerServerSet;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for TermServerServerSet {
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
