// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 111860995a4f48e74727e51e6705e5c7d4f230d63ffc1555934ed0ecae1e5675

//! The inverse of α of `CommandSeq2` (RaftSessionsCluster.tla:31): the sequence of its items,
//! through `CommandSeq2::try_from_items`.

use raft_sessions::{Command, CommandSeq2};
use ultrastate_tla::Value;

use super::items;
use crate::{Decode, DecodeError};

impl Decode for CommandSeq2 {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let items = items(value, "CommandSeq2")?
            .iter()
            .map(<Command as Decode>::decode)
            .collect::<Result<Vec<_>, _>>()?;
        CommandSeq2::try_from_items(items).ok_or_else(|| {
            DecodeError::new(
                "CommandSeq2",
                value,
                "more items than it holds or one outside its set",
            )
        })
    }
}
