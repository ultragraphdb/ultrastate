// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 f96712600a30f0b3cdd4d719ec200f6531a198d8dd70f32248046234c1f70a58

//! The inverse of α of `TermServerSet` (RaftCluster.tla:65): the set of its elements, through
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
