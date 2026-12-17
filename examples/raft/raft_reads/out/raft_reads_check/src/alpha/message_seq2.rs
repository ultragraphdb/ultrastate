// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 3a313cc6f0e13b68c04d6d9bc18e1277efe4007698c074c5de106c3c21cff239

//! α of `MessageSeq2` (RaftReads.tla:48): the sequence of its items.

use raft_reads::MessageSeq2;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for MessageSeq2 {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        let items = self
            .iter()
            .map(|x| x.alpha(oracle))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Value::tuple(items))
    }
}
