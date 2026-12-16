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
// Content:    sha256 e5e1c2d87ea07337466971552bd8ff7a7859f8156a9898966a5f0276fb7afb2f

//! The inverse of α of `TermServerSet` (RaftCluster.tla:40): the set of its elements, through
//! `TermServerSet::try_from_elements`.

use raft::TermServerSet;
use ultrastate_tla::Value;

use super::{elements, tuple};
use crate::{Decode, DecodeError};

impl Decode for TermServerSet {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let elements = elements(value, "TermServerSet")?
            .iter()
            .map(|x| -> Result<_, DecodeError> {
                let [x0, x1] = tuple(x, "TermServerSet")?;
                Ok((i32::decode(&x0)?, i32::decode(&x1)?))
            })
            .collect::<Result<Vec<_>, _>>()?;
        TermServerSet::try_from_elements(elements)
            .ok_or_else(|| DecodeError::new("TermServerSet", value, "an element outside its set"))
    }
}
