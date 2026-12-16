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
// Content:    sha256 dcf9e0d7e19ec9836efa1e301c411b9460731b9e9aa8322021c0a88e798f5be9

//! `step`: a node's next state and outgoing message for one event, one module per event.

mod client_request;
mod commit;
mod crash;
mod do_view_change;
mod prepare;
mod prepare_ok;
mod recovery;
mod recovery_response;
mod send_commit;
mod send_do_view_change;
mod start_view;
mod start_view_change;
mod timeout;
use crate::{Event, EventCase, Node, NodeOut};
pub(crate) use client_request::step_client_request;
pub(crate) use commit::step_commit;
pub(crate) use crash::step_crash;
pub(crate) use do_view_change::step_do_view_change;
pub(crate) use prepare::step_prepare;
pub(crate) use prepare_ok::step_prepare_ok;
pub(crate) use recovery::step_recovery;
pub(crate) use recovery_response::step_recovery_response;
pub(crate) use send_commit::step_send_commit;
pub(crate) use send_do_view_change::step_send_do_view_change;
pub(crate) use start_view::step_start_view;
pub(crate) use start_view_change::step_start_view_change;
pub(crate) use timeout::step_timeout;

/// From `Step` (VsrReplica.tla:157).
#[must_use]
pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event(EventCase::ClientRequest { op: e_op }) => step_client_request(s, e_op),
        Event(EventCase::Prepare {
            v: e_v,
            op: e_op,
            n: e_n,
            k: e_k,
            ..
        }) => step_prepare(s, e_v, e_op, e_n, e_k),
        Event(EventCase::PrepareOk {
            v: e_v,
            n: e_n,
            i: e_i,
            ..
        }) => step_prepare_ok(s, e_v, e_n, e_i),
        Event(EventCase::SendCommit) => step_send_commit(s),
        Event(EventCase::Commit { v: e_v, k: e_k, .. }) => step_commit(s, e_v, e_k),
        Event(EventCase::Timeout) => step_timeout(s),
        Event(EventCase::StartViewChange { v: e_v, i: e_i, .. }) => {
            step_start_view_change(s, e_v, e_i)
        }
        Event(EventCase::SendDoViewChange) => step_send_do_view_change(s),
        Event(EventCase::DoViewChange {
            v: e_v,
            l: e_l,
            vn: e_vn,
            k: e_k,
            i: e_i,
            ..
        }) => step_do_view_change(s, e_v, e_l, e_vn, e_k, e_i),
        Event(EventCase::StartView {
            v: e_v,
            l: e_l,
            k: e_k,
            ..
        }) => step_start_view(s, e_v, e_l, e_k),
        Event(EventCase::Crash) => step_crash(s),
        Event(EventCase::Recovery { i: e_i, x: e_x, .. }) => step_recovery(s, e_i, e_x),
        Event(EventCase::RecoveryResponse {
            v: e_v,
            x: e_x,
            l: e_l,
            k: e_k,
            j: e_j,
            ..
        }) => step_recovery_response(s, e_v, e_x, e_l, e_k, e_j),
    }
}
