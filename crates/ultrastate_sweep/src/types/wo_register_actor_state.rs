// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The state of a write-once register actor.

use crate::{Rewrite, RewritePlan};

/// The state of a [`WORegisterActor`](crate::WORegisterActor).
#[derive(Clone, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub enum WORegisterActorState<ServerState, RequestId> {
    /// A client: the request it awaits a reply to, if any, and the number
    /// of requests it sent.
    Client {
        /// The request awaiting a reply.
        awaiting: Option<RequestId>,
        /// The requests sent.
        op_count: u64,
    },
    /// A server's state.
    Server(ServerState),
}

impl<R, ServerState, RequestId> Rewrite<R> for WORegisterActorState<ServerState, RequestId>
where
    ServerState: Rewrite<R> + Clone,
    RequestId: Clone,
{
    /// A server's state rewritten; a client's kept.
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        match self {
            WORegisterActorState::Client { .. } => self.clone(),
            WORegisterActorState::Server(state) => {
                WORegisterActorState::Server(state.rewrite(plan))
            }
        }
    }
}
