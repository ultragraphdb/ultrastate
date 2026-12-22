// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 549cd341d571d98a4e6748babf0fa8f113bde4b5e5ee532257f512d6d34aea77

//! The types of the node, one module each.

mod entry;
mod entry_seq1;
mod entry_seq2;
mod event;
mod int;
mod local_event;
mod message;
mod message_seq2;
mod node;
mod node_out;
mod role;
mod set;
pub use entry::Entry;
pub use entry_seq1::EntrySeq1;
pub use entry_seq2::EntrySeq2;
pub use event::{Event, EventCase};
pub use int::Int;
pub use local_event::{LocalEvent, LocalEventCase};
pub use message::{Message, MessageCase};
pub use message_seq2::MessageSeq2;
pub use node::Node;
pub use node_out::NodeOut;
pub use role::Role;
pub use set::Set;
