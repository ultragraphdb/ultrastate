// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 fbb4494e36b5a815f91ec2d66d623c0ec79aae98b7a9b12722185b7fedd65f46

//! `step`: a priest's next state and outgoing message for one event, one module per event.

mod begin_ballot;
mod forget;
mod last_vote;
mod next_ballot;
mod send_begin_ballot;
mod send_last_vote;
mod send_next_ballot;
mod send_success;
mod send_voted;
mod start_polling;
mod succeed;
mod success;
mod try_new_ballot;
mod voted;
use crate::{Event, Node, NodeOut};
pub(crate) use begin_ballot::step_begin_ballot;
pub(crate) use forget::step_forget;
pub(crate) use last_vote::step_last_vote;
pub(crate) use next_ballot::step_next_ballot;
pub(crate) use send_begin_ballot::step_send_begin_ballot;
pub(crate) use send_last_vote::step_send_last_vote;
pub(crate) use send_next_ballot::step_send_next_ballot;
pub(crate) use send_success::step_send_success;
pub(crate) use send_voted::step_send_voted;
pub(crate) use start_polling::step_start_polling;
pub(crate) use succeed::step_succeed;
pub(crate) use success::step_success;
pub(crate) use try_new_ballot::step_try_new_ballot;
pub(crate) use voted::step_voted;

/// From `Step` (SynodPriest.tla:103).
#[must_use]
pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event::TryNewBallot { b: e_b } => step_try_new_ballot(s, e_b),
        Event::SendNextBallot { to: e_to } => step_send_next_ballot(s, e_to),
        Event::NextBallot { b: e_b, .. } => step_next_ballot(s, e_b),
        Event::SendLastVote => step_send_last_vote(s),
        Event::LastVote {
            b: e_b,
            pst: e_pst,
            vbal: e_vbal,
            vdec: e_vdec,
            ..
        } => step_last_vote(s, e_b, e_pst, e_vbal, e_vdec),
        Event::StartPolling { q: e_q, d: e_d } => step_start_polling(s, e_q, e_d),
        Event::SendBeginBallot { to: e_to } => step_send_begin_ballot(s, e_to),
        Event::BeginBallot { b: e_b, d: e_d, .. } => step_begin_ballot(s, e_b, e_d),
        Event::SendVoted => step_send_voted(s),
        Event::Voted {
            b: e_b, pst: e_pst, ..
        } => step_voted(s, e_b, e_pst),
        Event::Succeed => step_succeed(s),
        Event::SendSuccess { to: e_to } => step_send_success(s, e_to),
        Event::Success { d: e_d, .. } => step_success(s, e_d),
        Event::Forget => step_forget(s),
    }
}
