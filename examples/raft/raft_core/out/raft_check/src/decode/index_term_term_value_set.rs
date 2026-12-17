// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:50 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     04b8e772c7e5 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 b6467c7438d6bd2c3b04b1f2ffccb433f0662e9f94432fcecb933ce87a15089e

//! The inverse of α of `IndexTermTermValueSet` (RaftCluster.tla:69): the set of its elements,
//! through `IndexTermTermValueSet::try_from_elements`.

use raft::IndexTermTermValueSet;
use ultrastate_tla::Value;

use super::{elements, tuple};
use crate::{Decode, DecodeError};

impl Decode for IndexTermTermValueSet {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let elements = elements(value, "IndexTermTermValueSet")?
            .iter()
            .map(|x| -> Result<_, DecodeError> {
                let [x0, x1, x2, x3] = tuple(x, "IndexTermTermValueSet")?;
                Ok((
                    i32::decode(&x0)?,
                    i32::decode(&x1)?,
                    i32::decode(&x2)?,
                    i32::decode(&x3)?,
                ))
            })
            .collect::<Result<Vec<_>, _>>()?;
        IndexTermTermValueSet::try_from_elements(elements).ok_or_else(|| {
            DecodeError::new("IndexTermTermValueSet", value, "an element outside its set")
        })
    }
}
