// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A register actor: a client that writes then reads, or a server.

use crate::utils::register_client::{first_request, next_request, Request};
use crate::{Actor, Id, Out, RegisterActor, RegisterActorState, RegisterMsg};
use std::borrow::Cow;
use std::fmt::Debug;
use std::hash::Hash;

/// The message of `request`.
fn request_msg<I>(request: &Request) -> RegisterMsg<u64, char, I> {
    match request.put {
        Some(value) => RegisterMsg::Put(request.request_id, value),
        None => RegisterMsg::Get(request.request_id),
    }
}

impl<ServerActor, InternalMsg> Actor for RegisterActor<ServerActor>
where
    ServerActor: Actor<Msg = RegisterMsg<u64, char, InternalMsg>>,
    InternalMsg: Clone + Debug + Eq + Hash,
{
    type Msg = RegisterMsg<u64, char, InternalMsg>;
    type State = RegisterActorState<ServerActor::State, u64>;
    type Timer = ServerActor::Timer;
    type Random = ServerActor::Random;
    type Storage = ServerActor::Storage;

    fn name(&self) -> String {
        match self {
            RegisterActor::Client { .. } => "Client".to_owned(),
            RegisterActor::Server(server) => {
                let name = server.name();
                if name.is_empty() {
                    "Server".to_owned()
                } else {
                    name
                }
            }
        }
    }

    fn on_start(&self, id: Id, storage: &Option<Self::Storage>, o: &mut Out<Self>) -> Self::State {
        match self {
            RegisterActor::Client {
                put_count,
                server_count,
            } => {
                let request = first_request(u64::from(id), *server_count as u64);
                if *put_count == 0 {
                    return RegisterActorState::Client {
                        awaiting: None,
                        op_count: 0,
                    };
                }
                o.send(request.dst, request_msg(&request));
                RegisterActorState::Client {
                    awaiting: Some(request.request_id),
                    op_count: 1,
                }
            }
            RegisterActor::Server(server) => {
                let mut server_out = Out::new();
                let state =
                    RegisterActorState::Server(server.on_start(id, storage, &mut server_out));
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
                RegisterActor::Client {
                    put_count,
                    server_count,
                },
                RegisterActorState::Client {
                    awaiting: Some(awaiting),
                    op_count,
                },
            ) => match msg {
                RegisterMsg::PutOk(request_id) if request_id == *awaiting => {
                    let request = next_request(
                        u64::from(id),
                        *server_count as u64,
                        *op_count,
                        *put_count as u64,
                    );
                    o.send(request.dst, request_msg(&request));
                    *state = Cow::Owned(RegisterActorState::Client {
                        awaiting: Some(request.request_id),
                        op_count: op_count + 1,
                    });
                }
                RegisterMsg::GetOk(request_id, _) if request_id == *awaiting => {
                    *state = Cow::Owned(RegisterActorState::Client {
                        awaiting: None,
                        op_count: op_count + 1,
                    });
                }
                RegisterMsg::Internal(_)
                | RegisterMsg::Put(_, _)
                | RegisterMsg::Get(_)
                | RegisterMsg::PutOk(_)
                | RegisterMsg::GetOk(_, _) => {}
            },
            (RegisterActor::Server(server), RegisterActorState::Server(server_state)) => {
                let mut server_state = Cow::Borrowed(server_state);
                let mut server_out = Out::new();
                server.on_msg(id, &mut server_state, src, msg, &mut server_out);
                if let Cow::Owned(server_state) = server_state {
                    *state = Cow::Owned(RegisterActorState::Server(server_state));
                }
                o.append(&mut server_out);
            }
            (RegisterActor::Client { .. }, _) | (RegisterActor::Server(_), _) => {}
        }
    }

    fn on_timeout(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        timer: &Self::Timer,
        o: &mut Out<Self>,
    ) {
        if let (RegisterActor::Server(server), RegisterActorState::Server(server_state)) =
            (self, &**state)
        {
            let mut server_state = Cow::Borrowed(server_state);
            let mut server_out = Out::new();
            server.on_timeout(id, &mut server_state, timer, &mut server_out);
            if let Cow::Owned(server_state) = server_state {
                *state = Cow::Owned(RegisterActorState::Server(server_state));
            }
            o.append(&mut server_out);
        }
    }
}
