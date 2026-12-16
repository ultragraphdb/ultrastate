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
// Content:    sha256 e417dcdd78289e37c2fdf0ff5137c0e50177e69458c1f578566785315ad33c6b

//! The types of the node, one module each.

mod event;
mod int;
mod int_seq1;
mod local_event;
mod message;
mod message_seq2;
mod node;
mod node_out;
mod set;
mod status;
pub use event::{Event, EventCase};
pub use int::Int;
pub use int_seq1::IntSeq1;
pub use local_event::{LocalEvent, LocalEventCase};
pub use message::{Message, MessageCase};
pub use message_seq2::MessageSeq2;
pub use node::Node;
pub use node_out::NodeOut;
pub use set::Set;
pub use status::Status;
