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
// Content:    sha256 7760ffb47c3d82c78e366ab118ca4f1d3bdc63898ff8101c92de507cae251811

//! The type `Command`.

use crate::{narrow, Int};

/// `Command` (RaftSessionsCluster.tla:27).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Command {
    /// `client` (RaftSessionsCluster.tla:27).
    pub(crate) client: Int,
    /// `serial` (RaftSessionsCluster.tla:27).
    pub(crate) serial: Int,
}

impl Command {
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn try_new(client: i32, serial: i32) -> Option<Self> {
        let valid = (0..=1).contains(&client) && serial == 1;
        if !valid {
            return None;
        }
        Some(Self {
            client: narrow(client),
            serial: narrow(serial),
        })
    }

    /// `client` (RaftSessionsCluster.tla:27).
    #[must_use]
    pub fn client(&self) -> i32 {
        i32::from(self.client)
    }

    /// `serial` (RaftSessionsCluster.tla:27).
    #[must_use]
    pub fn serial(&self) -> i32 {
        i32::from(self.serial)
    }
}
