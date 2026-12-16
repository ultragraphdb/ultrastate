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
// Content:    sha256 0cef805af01f73ba732ac5d347cb854c5909f5841a66de9cc5861fcbac59211c

//! The inverse of α of `IndexTermTermValueSet` (RaftCluster.tla:41): the set of its elements,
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
