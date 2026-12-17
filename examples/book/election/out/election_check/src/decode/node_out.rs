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
// Content:    sha256 d5f1d24bc2d3b200c133ef15e1d33bd4a4270a8abae549e0ac3d90b3d9c0389b

//! The inverse of α of `NodeOut` (ElectionNode.tla:39): its record, through `NodeOut::try_new`.

use election::NodeOut;
use ultrastate_tla::Value;

use super::record;
use crate::{Decode, DecodeError};

impl Decode for NodeOut {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let [x0, x1] = record(value, "NodeOut", ["node", "out"])?;
        NodeOut::try_new(Decode::decode(&x0)?, Decode::decode(&x1)?)
            .ok_or_else(|| DecodeError::new("NodeOut", value, "a field outside its set"))
    }
}
