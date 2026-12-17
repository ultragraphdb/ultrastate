// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Running the store and the program to the end of what is under way.

use super::SimNodeIo;
use synod_node::{Identity, Status, Store, StoreStatus, SynodProgram};

/// No row of disk operations needs more calls than this.
const CALLS_MOST: usize = 100;

/// The number of the group in all tests.
pub const GROUP: u64 = 7;

/// Node `me` of this group.
pub fn identity(me: i32) -> Identity {
    Identity::new(GROUP, me).unwrap()
}

/// Polls `store` until nothing is under way.
pub fn settle_store(store: &mut Store, io: &mut SimNodeIo) -> StoreStatus {
    (0..CALLS_MOST)
        .map(|_| store.poll(io))
        .find(|status| !matches!(status, StoreStatus::Working(_)))
        .unwrap()
}

/// Polls `program` until nothing is under way.
pub fn settle(program: &mut SynodProgram, io: &mut SimNodeIo) -> Status {
    (0..CALLS_MOST)
        .map(|_| program.poll(io))
        .find(|status| *status != Status::Working)
        .unwrap()
}
