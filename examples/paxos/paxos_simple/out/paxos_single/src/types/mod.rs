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
// Content:    sha256 709bd7c8bc025fb5b2b612b7691ea29d8929d417b4f0667524cf16031e39a691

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
pub use event::Event;
pub use int::Int;
pub use local_event::LocalEvent;
pub use message::Message;
pub use node::Node;
pub use node_out::NodeOut;
pub use set::Set;
pub use status::Status;
pub use vote_slot::VoteSlot;
