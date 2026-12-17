// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The types of the program.

mod disk_op;
mod finished;
mod frame;
mod identity;
mod place;
mod record;
mod status;
mod store;
mod stored_node;
mod synod_program;

pub use disk_op::DiskOp;
pub use finished::Finished;
pub use frame::{Frame, FRAME};
pub use identity::Identity;
pub use place::Place;
pub use record::{Record, BLOCK};
pub use status::Status;
pub use store::{Store, StoreStatus};
pub use stored_node::StoredNode;
pub use synod_program::SynodProgram;
