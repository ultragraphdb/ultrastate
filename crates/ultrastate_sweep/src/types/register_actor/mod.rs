// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The clients and servers of a register service under test.

mod register_actor_actor;

/// A client or server of a register service, for an
/// [`ActorModel`](crate::ActorModel).
///
/// Servers come first among the model's actors, clients after them: a
/// client `i` sends its `k`th request to server `(i + k) % server_count`.
/// Client `i` writes `'A' + (i - server_count)`, then writes
/// `'Z' - (i - server_count)` until it has made `put_count` writes, then
/// reads once.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RegisterActor<ServerActor> {
    /// A client.
    Client {
        /// The writes it makes before it reads.
        put_count: usize,
        /// The number of servers, which precede the clients.
        server_count: usize,
    },
    /// A server.
    Server(ServerActor),
}
