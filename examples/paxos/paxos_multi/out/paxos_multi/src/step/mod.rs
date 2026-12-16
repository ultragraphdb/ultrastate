// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 3947a6869e7b1277714dec64b291bc3a6afeab6bed67eabc0b48121784069b16

//! `step`: a node's next state and outgoing message for one event, one module per event.

mod begin_ballot;
mod forget;
mod last_vote;
mod next_ballot;
mod propose;
mod success;
mod try_new_ballot;
mod voted;
use crate::{Event, EventCase, Node, NodeOut};
pub(crate) use begin_ballot::step_begin_ballot;
pub(crate) use forget::step_forget;
pub(crate) use last_vote::step_last_vote;
pub(crate) use next_ballot::step_next_ballot;
pub(crate) use propose::step_propose;
pub(crate) use success::step_success;
pub(crate) use try_new_ballot::step_try_new_ballot;
pub(crate) use voted::step_voted;

/// From `Step` (ParliamentLegislator.tla:125).
#[must_use]
pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event(EventCase::TryNewBallot { b: e_b }) => step_try_new_ballot(s, e_b),
        Event(EventCase::NextBallot { b: e_b, n: e_n, .. }) => step_next_ballot(s, e_b, e_n),
        Event(EventCase::LastVote {
            b: e_b,
            pst: e_pst,
            vote: e_vote,
            known: e_known,
            ..
        }) => step_last_vote(s, e_b, e_pst, e_vote, e_known),
        Event(EventCase::Propose { num: e_num, d: e_d }) => step_propose(s, e_num, e_d),
        Event(EventCase::BeginBallot {
            b: e_b,
            q: e_q,
            num: e_num,
            d: e_d,
            ..
        }) => step_begin_ballot(s, e_b, e_q, e_num, e_d),
        Event(EventCase::Voted {
            b: e_b,
            num: e_num,
            pst: e_pst,
            ..
        }) => step_voted(s, e_b, e_num, e_pst),
        Event(EventCase::Success {
            num: e_num, d: e_d, ..
        }) => step_success(s, e_num, e_d),
        Event(EventCase::Forget) => step_forget(s),
    }
}
