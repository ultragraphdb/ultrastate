// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 f111643c5caac8a49d8aaa799a1d7ce38aa8e849ffc1ad2604cc97adfd8b541e

//! α of `RaftSessionsCluster`, the state of `RaftSessionsCluster.tla`: α of `nodes`, `net`,
//! `log`, `ran`, `skipped`, `agreed`, in the order the specification declares them, and whether
//! α's inverse gives each back.

use std::sync::Arc;

use raft_sessions::RaftSessionsCluster;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::{Alpha, AlphaState, Decode, DecodeError};

impl AlphaState for RaftSessionsCluster {
    fn alpha_state(&self, oracle: &Oracle) -> Result<Arc<[Value]>, OracleError> {
        Ok(Arc::from(vec![
            self.nodes().alpha(oracle)?,
            self.net().alpha(oracle)?,
            self.log().alpha(oracle)?,
            self.ran().alpha(oracle)?,
            self.skipped().alpha(oracle)?,
            self.agreed().alpha(oracle)?,
        ]))
    }

    fn state_decoded_from(&self, state: &[Value]) -> Result<bool, DecodeError> {
        let [v0, v1, v2, v3, v4, v5] = state else {
            return Ok(false);
        };
        Ok(self.nodes().decoded_from(v0)?
            && self.net().decoded_from(v1)?
            && self.log().decoded_from(v2)?
            && self.ran().decoded_from(v3)?
            && self.skipped().decoded_from(v4)?
            && self.agreed().decoded_from(v5)?)
    }
}
