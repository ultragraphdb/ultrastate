// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 ed115e5a49ff2fbd05141c5b88c8bd40dad0c5c4f0f52abd1d76e9cfb5ee8286

//! The types of the node, one module each.

mod event;
mod int;
mod local_event;
mod message;
mod node;
mod node_out;
mod set;
pub use event::{Event, EventCase};
pub use int::Int;
pub use local_event::{LocalEvent, LocalEventCase};
pub use message::{Message, MessageCase};
pub use node::Node;
pub use node_out::NodeOut;
pub use set::Set;
