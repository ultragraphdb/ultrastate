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
// Content:    sha256 bbd87789e955cdcff00aac758232f00809a5e2591d0b649f378395a4948068a5

//! α of `RaftTransferCluster`, the state of `RaftTransferCluster.tla`: α of `nodes`, `net`,
//! `begun`, `held`, in the order the specification declares them, and whether α's inverse gives
//! each back.

use std::sync::Arc;

use raft_transfer::RaftTransferCluster;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::{Alpha, AlphaState, Decode, DecodeError};

impl AlphaState for RaftTransferCluster {
    fn alpha_state(&self, oracle: &Oracle) -> Result<Arc<[Value]>, OracleError> {
        Ok(Arc::from(vec![
            self.nodes().alpha(oracle)?,
            self.net().alpha(oracle)?,
            self.begun().alpha(oracle)?,
            self.held().alpha(oracle)?,
        ]))
    }

    fn state_decoded_from(&self, state: &[Value]) -> Result<bool, DecodeError> {
        let [v0, v1, v2, v3] = state else {
            return Ok(false);
        };
        Ok(self.nodes().decoded_from(v0)?
            && self.net().decoded_from(v1)?
            && self.begun().decoded_from(v2)?
            && self.held().decoded_from(v3)?)
    }
}
