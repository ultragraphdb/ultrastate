// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The requests of the clients of the register actors.

use crate::Id;

/// A client's request: its recipient, its identifier, and the value to
/// write, or `None` for a read.
pub(crate) struct Request {
    pub(crate) dst: Id,
    pub(crate) request_id: u64,
    pub(crate) put: Option<char>,
}

/// The offset of client `index` among the clients.
fn offset(index: u64, server_count: u64) -> u8 {
    u8::try_from(index - server_count).unwrap_or(u8::MAX)
}

/// The first request of client `index`: a write of `'A'` plus its offset,
/// to server `index % server_count`.
///
/// # Panics
///
/// If `index` is below `server_count`: clients follow the servers.
pub(crate) fn first_request(index: u64, server_count: u64) -> Request {
    assert!(
        index >= server_count,
        "register clients must be added to the model after servers"
    );
    Request {
        dst: Id::new(index % server_count),
        request_id: index,
        put: Some(char::from(b'A'.wrapping_add(offset(index, server_count)))),
    }
}

/// The request client `index` sends after `op_count` requests: a write of
/// `'Z'` minus its offset while it has made fewer than `put_count`, then a
/// read; to server `(index + op_count) % server_count`.
pub(crate) fn next_request(
    index: u64,
    server_count: u64,
    op_count: u64,
    put_count: u64,
) -> Request {
    let put =
        (op_count < put_count).then(|| char::from(b'Z'.wrapping_sub(offset(index, server_count))));
    Request {
        dst: Id::new((index + op_count) % server_count),
        request_id: (op_count + 1) * index,
        put,
    }
}
