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
// Content:    sha256 3b2b36c17a87dc338dbf5f5c122f5f4c825f04550ba44fbb0b4c0130e0647da5

//! `step`: a node's next state and outgoing message for one event, one module per event.

mod ask;
mod campaign;
mod crash;
mod grant;
mod win;
use crate::{Event, EventCase, Node, NodeOut};
pub(crate) use ask::step_ask;
pub(crate) use campaign::step_campaign;
pub(crate) use crash::step_crash;
pub(crate) use grant::step_grant;
pub(crate) use win::step_win;

/// From `Step` (ElectionNode.tla:41).
#[must_use]
pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event(EventCase::Campaign { to: e_to }) => step_campaign(s, e_to),
        Event(EventCase::Ask { from: e_from, .. }) => step_ask(s, e_from),
        Event(EventCase::Grant { from: e_from, .. }) => step_grant(s, e_from),
        Event(EventCase::Win) => step_win(s),
        Event(EventCase::Crash) => step_crash(s),
    }
}
