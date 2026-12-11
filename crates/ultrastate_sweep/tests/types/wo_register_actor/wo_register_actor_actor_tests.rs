// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A write-once register service under test: clients that write then
//! read, a single-copy server, and its history tested for linearizability.

use std::borrow::Cow;
use ultrastate_sweep::{
    Actor, ActorModel, ActorModelAction, DiscoveryClassification, Expectation, Id,
    LinearizabilityTester, Model, Out, Rewrite, RewritePlan, SweepError, WORegister,
    WORegisterActor, WORegisterActorState, WORegisterMsg,
};

/// A server that keeps the first value written.
#[derive(Clone)]
struct WriteOnceServer {
    /// A deliberate bug: a second write of another value replaces the first
    /// and succeeds.
    overwrites: bool,
}

/// The server as it should be.
const ONCE: WriteOnceServer = WriteOnceServer { overwrites: false };

type Msg = WORegisterMsg<u64, char, ()>;

impl Actor for WriteOnceServer {
    type Msg = Msg;
    type State = Option<char>;
    type Timer = ();
    type Random = ();
    type Storage = ();

    fn on_start(&self, _id: Id, _storage: &Option<()>, _o: &mut Out<Self>) -> Self::State {
        None
    }

    fn on_msg(
        &self,
        _id: Id,
        state: &mut Cow<'_, Self::State>,
        src: Id,
        msg: Msg,
        o: &mut Out<Self>,
    ) {
        match msg {
            WORegisterMsg::Put(request_id, value) => match **state {
                None => {
                    *state.to_mut() = Some(value);
                    o.send(src, WORegisterMsg::PutOk(request_id));
                }
                Some(held) if held == value => o.send(src, WORegisterMsg::PutOk(request_id)),
                Some(_) if self.overwrites => {
                    *state.to_mut() = Some(value);
                    o.send(src, WORegisterMsg::PutOk(request_id));
                }
                Some(_) => o.send(src, WORegisterMsg::PutFail(request_id)),
            },
            WORegisterMsg::Get(request_id) => {
                if let Some(held) = **state {
                    o.send(src, WORegisterMsg::GetOk(request_id, held));
                }
            }
            WORegisterMsg::Internal(())
            | WORegisterMsg::PutOk(_)
            | WORegisterMsg::PutFail(_)
            | WORegisterMsg::GetOk(_, _) => {}
        }
    }

    fn name(&self) -> String {
        "Write-once server".to_owned()
    }
}

type History = LinearizabilityTester<Id, WORegister<char>>;

fn model() -> ActorModel<WORegisterActor<WriteOnceServer>, (), History> {
    model_of(ONCE, 2)
}

/// `clients` clients of `server`, each writing twice.
fn model_of(
    server: WriteOnceServer,
    clients: usize,
) -> ActorModel<WORegisterActor<WriteOnceServer>, (), History> {
    ActorModel::new((), LinearizabilityTester::new(WORegister::new(None)))
        .actor(WORegisterActor::Server(server))
        .actors((0..clients).map(|_| WORegisterActor::Client {
            put_count: 2,
            server_count: 1,
        }))
        .property(Expectation::Always, "linearizable", |_, state| {
            state.history().serialized_history().is_some()
        })
        .property(Expectation::Sometimes, "a write failed", |_, state| {
            state
                .network()
                .iter_all()
                .any(|env| matches!(env.msg(), WORegisterMsg::PutFail(_)))
        })
        .property(Expectation::Sometimes, "both clients done", |_, state| {
            state
                .actor_states()
                .iter()
                .skip(1)
                .all(|s| matches!(**s, WORegisterActorState::Client { awaiting: None, .. }))
        })
        .record_msg_in(WORegisterMsg::record_returns)
        .record_msg_out(WORegisterMsg::record_invocations)
}

#[test]
fn a_single_copy_write_once_register_is_linearizable() {
    let checker = model().checker().spawn_bfs().join();
    let receipt = checker.assert_properties().unwrap();
    assert!(receipt.states() > 1);
}

#[test]
fn a_server_that_overwrites_is_found_not_linearizable() {
    // One client: a history that is not linearizable is costly to tell, and
    // the run tells it of every state that holds one.
    let checker = model_of(WriteOnceServer { overwrites: true }, 1)
        .checker()
        .spawn_bfs()
        .join();
    assert!(matches!(
        checker.assert_properties(),
        Err(SweepError::Discovered {
            property: "linearizable",
            classification: DiscoveryClassification::Counterexample,
            ..
        })
    ));
    let (server, client) = (Id::from(0), Id::from(1));
    let deliver = |src, dst, msg| ActorModelAction::Deliver { src, dst, msg };
    // The shortest: a client's write acknowledged, and its second write, of
    // another value, acknowledged too.
    let shortest = [
        deliver(client, server, WORegisterMsg::Put(1, 'A')),
        deliver(server, client, WORegisterMsg::PutOk(1)),
        deliver(client, server, WORegisterMsg::Put(2, 'Z')),
        deliver(server, client, WORegisterMsg::PutOk(2)),
    ];
    assert_eq!(
        checker.discovery("linearizable").unwrap().into_actions(),
        shortest
    );
    checker.assert_discovery("linearizable", &shortest).unwrap();
}

#[test]
fn names_clients_and_servers() {
    let client = WORegisterActor::<WriteOnceServer>::Client {
        put_count: 1,
        server_count: 1,
    };
    assert_eq!(client.name(), "Client");
    assert_eq!(WORegisterActor::Server(ONCE).name(), "Write-once server");
}

#[test]
fn a_client_without_writes_reads_nothing() {
    let client = WORegisterActor::<WriteOnceServer>::Client {
        put_count: 0,
        server_count: 1,
    };
    let mut out = Out::new();
    let state = client.on_start(Id::from(1_usize), &None, &mut out);
    assert_eq!(
        state,
        WORegisterActorState::Client {
            awaiting: None,
            op_count: 0
        }
    );
    assert!(out.is_empty());
}

#[test]
#[should_panic(expected = "register clients must be added to the model after servers")]
fn a_client_before_the_servers_is_refused() {
    let client = WORegisterActor::<WriteOnceServer>::Client {
        put_count: 1,
        server_count: 1,
    };
    let _state = client.on_start(Id::from(0_usize), &None, &mut Out::new());
}

#[test]
fn rewrites_server_states_and_messages() {
    let plan = RewritePlan::<Id, _>::from_values_to_sort(&[1, 0]);
    let server: WORegisterActorState<Id, u64> = WORegisterActorState::Server(Id::from(0_usize));
    assert_eq!(
        server.rewrite(&plan),
        WORegisterActorState::Server(Id::from(1_usize))
    );
    let client: WORegisterActorState<Id, u64> = WORegisterActorState::Client {
        awaiting: Some(3),
        op_count: 1,
    };
    assert_eq!(client.rewrite(&plan), client);
    let id = Id::from(0_usize);
    let renamed = Id::from(1_usize);
    type IdMsg = WORegisterMsg<u64, Id, Id>;
    let cases: [(IdMsg, IdMsg); 6] = [
        (
            WORegisterMsg::Internal(id),
            WORegisterMsg::Internal(renamed),
        ),
        (WORegisterMsg::Put(1, id), WORegisterMsg::Put(1, renamed)),
        (WORegisterMsg::Get(1), WORegisterMsg::Get(1)),
        (WORegisterMsg::PutOk(1), WORegisterMsg::PutOk(1)),
        (WORegisterMsg::PutFail(1), WORegisterMsg::PutFail(1)),
        (
            WORegisterMsg::GetOk(1, id),
            WORegisterMsg::GetOk(1, renamed),
        ),
    ];
    for (msg, expected) in cases {
        assert_eq!(msg.rewrite(&plan), expected);
    }
}
