// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The program around one node of single-decree Paxos, `paxos_single`: the bytes of its messages and
//! of its stored record, the store, and the loop that steps, stores, and only then sends.
//!
//! The program keeps rules 1 to 5 of `docs/PROOF_TRANSFER.md`, "What the calling program must do".
//! Rule 6, one process for each node, is the caller's. It does no I/O of its own: it starts each
//! operation on a [`NodeIo`] and asks later whether it has finished.
//!
//! [`SynodProgram::create`] makes the store of a node, once. [`SynodProgram::start`] runs the node
//! from its store, the first time and after every crash.
#![no_std]
#![forbid(unsafe_code)]

mod errors;
mod traits;
mod types;
mod utils;

pub use errors::{Busy, FrameError, ReceiveError, RecordError};
pub use traits::NodeIo;
pub use types::{
    DiskOp, Finished, Frame, Identity, Place, Record, Status, Store, StoreStatus, StoredNode,
    SynodProgram, BLOCK, FRAME,
};
pub use utils::addressee;
