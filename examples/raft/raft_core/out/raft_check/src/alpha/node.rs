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
// Content:    sha256 614c2d8a4d9b266e7d5014d14da181b913e2e37fcacfd07880195f26506884ec

//! α of `Node` (RaftServer.tla:37): the record of its fields.

use raft::Node;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Node {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        Ok(oracle.record(vec![
            ("me", self.me().alpha(oracle)?),
            ("currentTerm", self.current_term().alpha(oracle)?),
            ("votedFor", self.voted_for().alpha(oracle)?),
            ("log", self.log().alpha(oracle)?),
            ("state", self.state().alpha(oracle)?),
            ("commitIndex", self.commit_index().alpha(oracle)?),
            ("votesGranted", self.votes_granted().alpha(oracle)?),
            ("nextIndex", self.next_index().alpha(oracle)?),
            ("matchIndex", self.match_index().alpha(oracle)?),
        ]))
    }
}
