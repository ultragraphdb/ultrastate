// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 1e6f812feec369b09243b06477a11963cc674e4ddb1c8baccc76296c67412e8a

//! α of `VsrCluster`, the state of `VsrCluster.tla`: α of `nodes`, `net`, `committed`, in the
//! order the specification declares them, and whether α's inverse gives each back.

use std::sync::Arc;

use ultrastate_tla::{Oracle, OracleError, Value};
use vsr::VsrCluster;

use crate::{Alpha, AlphaState, Decode, DecodeError};

impl AlphaState for VsrCluster {
    fn alpha_state(&self, oracle: &Oracle) -> Result<Arc<[Value]>, OracleError> {
        Ok(Arc::from(vec![
            self.nodes().alpha(oracle)?,
            self.net().alpha(oracle)?,
            self.committed().alpha(oracle)?,
        ]))
    }

    fn state_decoded_from(&self, state: &[Value]) -> Result<bool, DecodeError> {
        let [v0, v1, v2] = state else {
            return Ok(false);
        };
        Ok(self.nodes().decoded_from(v0)?
            && self.net().decoded_from(v1)?
            && self.committed().decoded_from(v2)?)
    }
}
