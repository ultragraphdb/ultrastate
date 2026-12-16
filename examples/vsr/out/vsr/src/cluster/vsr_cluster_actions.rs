// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 c2ed6c8215dd71e9c57a2863e493d14871ac5f3c782fbf44416d9f345f32ecd1

//! The actions of `VsrCluster`.

use crate::{Action, Event, Message, MessageCase, VsrCluster, LOCAL_EVENT, REPLICA};

impl VsrCluster {
    /// The actions of `Next` (VsrCluster.tla:51) in this state, in order: each node of `Replica`
    /// with each event of `LocalEvent`, then each message of `net` delivered to its addressee,
    /// `to`.
    pub fn actions(&self) -> impl Iterator<Item = Action> + use<> {
        let net = self.net;
        REPLICA
            .into_iter()
            .flat_map(|i| LOCAL_EVENT.into_iter().map(move |e| Action::new(i, e)))
            .chain(
                net.iter()
                    .map(|m| Action::new(Self::addressee(m), Event::from(m))),
            )
    }

    /// The node `m` is addressed to: its field `to`.
    fn addressee(m: Message) -> i32 {
        match m {
            Message(MessageCase::Prepare { to, .. })
            | Message(MessageCase::PrepareOk { to, .. })
            | Message(MessageCase::Commit { to, .. })
            | Message(MessageCase::StartViewChange { to, .. })
            | Message(MessageCase::DoViewChange { to, .. })
            | Message(MessageCase::StartView { to, .. })
            | Message(MessageCase::Recovery { to, .. })
            | Message(MessageCase::RecoveryResponse { to, .. }) => i32::from(to),
        }
    }
}
