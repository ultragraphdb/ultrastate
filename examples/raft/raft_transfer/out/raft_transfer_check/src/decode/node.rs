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
// Content:    sha256 9d1b82aab6fe32af9d93092b6f132d0a85ea22503bd5a923601291cf7292d499

//! The inverse of α of `Node` (RaftTransfer.tla:34): its record, through `Node::try_new`.

use raft_transfer::Node;
use ultrastate_tla::Value;

use super::record;
use crate::{Decode, DecodeError};

impl Decode for Node {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let [x0, x1, x2, x3, x4] =
            record(value, "Node", ["me", "term", "leads", "target", "stand"])?;
        Node::try_new(
            i32::decode(&x0)?,
            i32::decode(&x1)?,
            Decode::decode(&x2)?,
            i32::decode(&x3)?,
            Decode::decode(&x4)?,
        )
        .ok_or_else(|| DecodeError::new("Node", value, "a field outside its set"))
    }
}
