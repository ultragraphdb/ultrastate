// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 1d52675672b564af2c2f8221d4a281bcad18fe2d9657af76a4e5fbb433ac36f0

//! The inverse of α of `Node` (ElectionNode.tla:24): its record, through `Node::try_new`.

use election::Node;
use ultrastate_tla::Value;

use super::record;
use crate::{Decode, DecodeError};

impl Decode for Node {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let [x0, x1, x2, x3] = record(value, "Node", ["me", "vote", "backers", "leader"])?;
        Node::try_new(
            i32::decode(&x0)?,
            i32::decode(&x1)?,
            Decode::decode(&x2)?,
            Decode::decode(&x3)?,
        )
        .ok_or_else(|| DecodeError::new("Node", value, "a field outside its set"))
    }
}
