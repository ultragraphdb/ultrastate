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
// Content:    sha256 eb12f53799c02c0a290896171dd4d0516c26f801a4da3e7a7c96d4acd7689c46

//! The inverse of α of `ServerTermReadSet` (RaftReadsCluster.tla:29): the set of its elements,
//! through `ServerTermReadSet::try_from_elements`.

use raft_reads::ServerTermReadSet;
use ultrastate_tla::Value;

use super::{elements, tuple};
use crate::{Decode, DecodeError};

impl Decode for ServerTermReadSet {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let elements = elements(value, "ServerTermReadSet")?
            .iter()
            .map(|x| -> Result<_, DecodeError> {
                let [x0, x1, x2] = tuple(x, "ServerTermReadSet")?;
                Ok((i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?))
            })
            .collect::<Result<Vec<_>, _>>()?;
        ServerTermReadSet::try_from_elements(elements).ok_or_else(|| {
            DecodeError::new("ServerTermReadSet", value, "an element outside its set")
        })
    }
}
