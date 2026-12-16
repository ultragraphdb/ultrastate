// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 11:22:07 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 607914a273f0, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 fd94165c211f3fb397e97244f255d55c0ca1a43799f813eaf17a27f567c63fb6

//! The types of the priest, one module each.

mod event;
mod int;
mod local_event;
mod message;
mod node;
mod node_out;
mod set;
mod status;
mod vote_slot;
pub use event::{Event, EventCase};
pub use int::Int;
pub use local_event::{LocalEvent, LocalEventCase};
pub use message::{Message, MessageCase};
pub use node::Node;
pub use node_out::NodeOut;
pub use set::Set;
pub use status::Status;
pub use vote_slot::VoteSlot;
