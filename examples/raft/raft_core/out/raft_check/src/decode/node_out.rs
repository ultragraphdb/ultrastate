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
// Content:    sha256 846ef0d0ef506c56bb6435fc0e86e4cb27dce244ef26a53c1f4ac86171942fb6

//! The inverse of α of `NodeOut` (RaftServer.tla:64): its record, through `NodeOut::try_new`.

use raft::NodeOut;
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
