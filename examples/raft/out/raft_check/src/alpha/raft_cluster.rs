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
// Content:    sha256 5eae681ee6a6260d00d4f8f3f6a035ff8ce36a1a254950de640e80d8ce12a631

//! α of `RaftCluster`, the state of `RaftCluster.tla`: α of `nodes`, `net`, `elected`,
//! `committed`, `applied`, in the order the specification declares them, and whether α's inverse
//! gives each back.

use std::sync::Arc;

use raft::RaftCluster;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::{Alpha, AlphaState, Decode, DecodeError};

impl AlphaState for RaftCluster {
    fn alpha_state(&self, oracle: &Oracle) -> Result<Arc<[Value]>, OracleError> {
        Ok(Arc::from(vec![
            self.nodes().alpha(oracle)?,
            self.net().alpha(oracle)?,
            self.elected().alpha(oracle)?,
            self.committed().alpha(oracle)?,
            self.applied().alpha(oracle)?,
        ]))
    }

    fn state_decoded_from(&self, state: &[Value]) -> Result<bool, DecodeError> {
        let [v0, v1, v2, v3, v4] = state else {
            return Ok(false);
        };
        Ok(self.nodes().decoded_from(v0)?
            && self.net().decoded_from(v1)?
            && self.elected().decoded_from(v2)?
            && self.committed().decoded_from(v3)?
            && self.applied().decoded_from(v4)?)
    }
}
