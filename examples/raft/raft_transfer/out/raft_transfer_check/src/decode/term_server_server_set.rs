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
// Content:    sha256 ebf8e350151eb01ca69f491f1376fe63ce0715461fca228f2e5c3b6b046300fc

//! The inverse of α of `TermServerServerSet` (RaftTransferCluster.tla:28): the set of its
//! elements, through `TermServerServerSet::try_from_elements`.

use raft_transfer::TermServerServerSet;
use ultrastate_tla::Value;

use super::{elements, tuple};
use crate::{Decode, DecodeError};

impl Decode for TermServerServerSet {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let elements = elements(value, "TermServerServerSet")?
            .iter()
            .map(|x| -> Result<_, DecodeError> {
                let [x0, x1, x2] = tuple(x, "TermServerServerSet")?;
                Ok((i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?))
            })
            .collect::<Result<Vec<_>, _>>()?;
        TermServerServerSet::try_from_elements(elements).ok_or_else(|| {
            DecodeError::new("TermServerServerSet", value, "an element outside its set")
        })
    }
}
