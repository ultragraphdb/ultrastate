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
// Content:    sha256 29e814ea6ac9cfd2c61c12a411b7e678b3b06d5081d4a278ce011d2a3f2469a1

//! The inverse of α of `Role` (RaftServer.tla:32): its string.

use raft::Role;
use ultrastate_tla::Value;

use super::string;
use crate::{Decode, DecodeError};

impl Decode for Role {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match string(value, "Role")? {
            "Follower" => Ok(Role::Follower),
            "Candidate" => Ok(Role::Candidate),
            "Leader" => Ok(Role::Leader),
            _ => Err(DecodeError::new("Role", value, "a string the type lacks")),
        }
    }
}
