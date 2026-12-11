// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The register clients and servers outside a full model: names, a client
//! without writes, and the order of the servers and clients.

use std::borrow::Cow;
use ultrastate_sweep::{Actor, Id, Out, RegisterActor, RegisterActorState, RegisterMsg};

/// A server that does nothing but answer timers.
#[derive(Clone)]
struct Quiet(&'static str);

impl Actor for Quiet {
    type Msg = RegisterMsg<u64, char, ()>;
    type State = u8;
    type Timer = ();
    type Random = ();
    type Storage = ();

    fn on_start(&self, _id: Id, _storage: &Option<()>, _o: &mut Out<Self>) -> u8 {
        0
    }

    fn on_timeout(&self, _id: Id, state: &mut Cow<'_, u8>, _timer: &(), _o: &mut Out<Self>) {
        *state.to_mut() += 1;
    }

    fn name(&self) -> String {
        self.0.to_owned()
    }
}

#[test]
fn names_clients_and_servers() {
    let client = RegisterActor::<Quiet>::Client {
        put_count: 1,
        server_count: 1,
    };
    assert_eq!(client.name(), "Client");
    assert_eq!(RegisterActor::Server(Quiet("")).name(), "Server");
    assert_eq!(RegisterActor::Server(Quiet("Q")).name(), "Q");
}

#[test]
fn a_client_without_writes_sends_nothing() {
    let client = RegisterActor::<Quiet>::Client {
        put_count: 0,
        server_count: 1,
    };
    let mut out = Out::new();
    let state = client.on_start(Id::from(1_usize), &None, &mut out);
    assert_eq!(
        state,
        RegisterActorState::Client {
            awaiting: None,
            op_count: 0
        }
    );
    assert!(out.is_empty());
}

#[test]
#[should_panic(expected = "register clients must be added to the model after servers")]
fn a_client_before_the_servers_is_refused() {
    let client = RegisterActor::<Quiet>::Client {
        put_count: 1,
        server_count: 1,
    };
    let _state = client.on_start(Id::from(0_usize), &None, &mut Out::new());
}

#[test]
fn a_server_handles_its_timers_and_a_client_ignores_them() {
    let server = RegisterActor::Server(Quiet(""));
    let mut out = Out::new();
    let start = server.on_start(Id::from(0_usize), &None, &mut out);
    let mut state = Cow::Borrowed(&start);
    server.on_timeout(Id::from(0_usize), &mut state, &(), &mut out);
    assert_eq!(*state, RegisterActorState::Server(1));

    let client = RegisterActor::<Quiet>::Client {
        put_count: 1,
        server_count: 1,
    };
    let client_start = client.on_start(Id::from(1_usize), &None, &mut out);
    let mut client_state = Cow::Borrowed(&client_start);
    client.on_timeout(Id::from(1_usize), &mut client_state, &(), &mut out);
    assert!(matches!(client_state, Cow::Borrowed(_)));
    // A reply to another request changes nothing.
    client.on_msg(
        Id::from(1_usize),
        &mut client_state,
        Id::from(0_usize),
        RegisterMsg::PutOk(99),
        &mut out,
    );
    assert!(matches!(client_state, Cow::Borrowed(_)));
}
