// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:54:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 f1b297c094aae60faa23cc7ba2b18033f166e6b0fd63e805ba15fbd2d2ba6aad
// Commit:     d7e03d915223 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 e0e9a4b1b92eb1b23bd3f6381c8901e9063f2ba6210becca3c3872a90a9ee279

//! The types of the node, one module each.

mod event;
mod int;
mod local_event;
mod message;
mod message_seq3;
mod node;
mod node_out;
mod set;
mod status;
mod vote;
pub use event::{Event, EventCase};
pub use int::Int;
pub use local_event::{LocalEvent, LocalEventCase};
pub use message::{Message, MessageCase};
pub use message_seq3::MessageSeq3;
pub use node::Node;
pub use node_out::NodeOut;
pub use set::Set;
pub use status::Status;
pub use vote::Vote;
