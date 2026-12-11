// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A write-once register actor: a client that writes then reads, or a
//! server.

use crate::utils::register_client::{first_request, next_request, Request};
use crate::{Actor, Id, Out, WORegisterActor, WORegisterActorState, WORegisterMsg};
use std::borrow::Cow;
use std::fmt::Debug;
use std::hash::Hash;

/// The message of `request`.
fn request_msg<I>(request: &Request) -> WORegisterMsg<u64, char, I> {
    match request.put {
        Some(value) => WORegisterMsg::Put(request.request_id, value),
        None => WORegisterMsg::Get(request.request_id),
    }
}

impl<ServerActor, InternalMsg> Actor for WORegisterActor<ServerActor>
where
    ServerActor: Actor<Msg = WORegisterMsg<u64, char, InternalMsg>>,
    InternalMsg: Clone + Debug + Eq + Hash,
{
    type Msg = WORegisterMsg<u64, char, InternalMsg>;
    type State = WORegisterActorState<ServerActor::State, u64>;
    type Timer = ServerActor::Timer;
    type Random = ServerActor::Random;
    type Storage = ServerActor::Storage;

    fn name(&self) -> String {
        match self {
            WORegisterActor::Client { .. } => "Client".to_owned(),
            WORegisterActor::Server(server) => server.name(),
        }
    }

    fn on_start(&self, id: Id, storage: &Option<Self::Storage>, o: &mut Out<Self>) -> Self::State {
        match self {
            WORegisterActor::Client {
                put_count,
                server_count,
            } => {
                let request = first_request(u64::from(id), *server_count as u64);
                if *put_count == 0 {
                    return WORegisterActorState::Client {
                        awaiting: None,
                        op_count: 0,
                    };
                }
                o.send(request.dst, request_msg(&request));
                WORegisterActorState::Client {
                    awaiting: Some(request.request_id),
                    op_count: 1,
                }
            }
            WORegisterActor::Server(server) => {
                let mut server_out = Out::new();
                let state =
                    WORegisterActorState::Server(server.on_start(id, storage, &mut server_out));
                o.append(&mut server_out);
                state
            }
        }
    }

    fn on_msg(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        src: Id,
        msg: Self::Msg,
        o: &mut Out<Self>,
    ) {
        match (self, &**state) {
            (
                WORegisterActor::Client {
                    put_count,
                    server_count,
                },
                WORegisterActorState::Client {
                    awaiting: Some(awaiting),
                    op_count,
                },
            ) => match msg {
                WORegisterMsg::PutOk(request_id) | WORegisterMsg::PutFail(request_id)
                    if request_id == *awaiting =>
                {
                    let request = next_request(
                        u64::from(id),
                        *server_count as u64,
                        *op_count,
                        *put_count as u64,
                    );
                    o.send(request.dst, request_msg(&request));
                    *state = Cow::Owned(WORegisterActorState::Client {
                        awaiting: Some(request.request_id),
                        op_count: op_count + 1,
                    });
                }
                WORegisterMsg::GetOk(request_id, _) if request_id == *awaiting => {
                    *state = Cow::Owned(WORegisterActorState::Client {
                        awaiting: None,
                        op_count: op_count + 1,
                    });
                }
                WORegisterMsg::Internal(_)
                | WORegisterMsg::Put(_, _)
                | WORegisterMsg::Get(_)
                | WORegisterMsg::PutOk(_)
                | WORegisterMsg::PutFail(_)
                | WORegisterMsg::GetOk(_, _) => {}
            },
            (WORegisterActor::Server(server), WORegisterActorState::Server(server_state)) => {
                let mut server_state = Cow::Borrowed(server_state);
                let mut server_out = Out::new();
                server.on_msg(id, &mut server_state, src, msg, &mut server_out);
                if let Cow::Owned(server_state) = server_state {
                    *state = Cow::Owned(WORegisterActorState::Server(server_state));
                }
                o.append(&mut server_out);
            }
            (WORegisterActor::Client { .. }, _) | (WORegisterActor::Server(_), _) => {}
        }
    }

    fn on_timeout(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        timer: &Self::Timer,
        o: &mut Out<Self>,
    ) {
        if let (WORegisterActor::Server(server), WORegisterActorState::Server(server_state)) =
            (self, &**state)
        {
            let mut server_state = Cow::Borrowed(server_state);
            let mut server_out = Out::new();
            server.on_timeout(id, &mut server_state, timer, &mut server_out);
            if let Cow::Owned(server_state) = server_state {
                *state = Cow::Owned(WORegisterActorState::Server(server_state));
            }
            o.append(&mut server_out);
        }
    }
}
