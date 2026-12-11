// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The clients and servers of a write-once register service under test.

mod wo_register_actor_actor;

/// A client or server of a write-once register service, for an
/// [`ActorModel`](crate::ActorModel). Clients behave as those of
/// [`RegisterActor`](crate::RegisterActor), and take a failed write as a
/// completed one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WORegisterActor<ServerActor> {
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
