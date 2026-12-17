// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! One node of the book's leader election, as a program: the generated core `election` decides,
//! [`Network`] carries its messages over UDP, and [`VoteFile`] keeps its vote across a crash.
//! [`StoredNode`] joins the core and the file, and [`Runner`] adds the network and the time.
#![forbid(unsafe_code)]

mod errors;
mod types;
mod utils;

pub use errors::NodeError;
pub use types::{Network, Runner, Status, StoredNode, VoteFile};
