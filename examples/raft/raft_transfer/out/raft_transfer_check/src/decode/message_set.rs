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
// Content:    sha256 faa2adbeeae89b5e6703d194dd4ad0dd8c5428e4243b95a3d3b13a5d9d7f02bb

//! The inverse of α of `MessageSet` (RaftTransferCluster.tla:27): the set of its elements, through
//! `MessageSet::try_from_elements`.

use raft_transfer::{Message, MessageSet};
use ultrastate_tla::Value;

use super::elements;
use crate::{Decode, DecodeError};

impl Decode for MessageSet {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let elements = elements(value, "MessageSet")?
            .iter()
            .map(<Message as Decode>::decode)
            .collect::<Result<Vec<_>, _>>()?;
        MessageSet::try_from_elements(elements)
            .ok_or_else(|| DecodeError::new("MessageSet", value, "an element outside its set"))
    }
}
