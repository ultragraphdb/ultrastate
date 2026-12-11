// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An actor system where each server exposes a rewritable single-copy register. Servers do not
//! provide consensus.

use std::borrow::Cow;
use ultrastate_sweep::{
    Actor, ActorModel, Expectation, Id, LinearizabilityTester, Model, Network, Out, Register,
    RegisterActor, RegisterMsg, WriteReporter,
};

/// The threads to check on: as many as the machine runs at once.
fn thread_count() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}

type RequestId = u64;
type Value = char;

#[derive(Clone)]
pub(crate) struct SingleCopyActor {
    /// The deliberate bug of [`SingleCopyModelCfg::reads_stale`].
    reads_stale: bool,
}

impl Actor for SingleCopyActor {
    type Msg = RegisterMsg<RequestId, Value, ()>;
    type State = Value;
    type Timer = ();
    type Random = ();
    type Storage = ();

    fn on_start(
        &self,
        _id: Id,
        _storage: &Option<Self::Storage>,
        _o: &mut Out<Self>,
    ) -> Self::State {
        Value::default()
    }

    fn on_msg(
        &self,
        _id: Id,
        state: &mut Cow<'_, Self::State>,
        src: Id,
        msg: Self::Msg,
        o: &mut Out<Self>,
    ) {
        match msg {
            RegisterMsg::Put(req_id, value) => {
                *state.to_mut() = value;
                o.send(src, RegisterMsg::PutOk(req_id));
            }
            RegisterMsg::Get(req_id) => {
                let value = if self.reads_stale {
                    Value::default()
                } else {
                    **state
                };
                o.send(src, RegisterMsg::GetOk(req_id, value));
            }
            RegisterMsg::Internal(()) | RegisterMsg::PutOk(_) | RegisterMsg::GetOk(_, _) => {}
        }
    }
}

#[derive(Clone)]
pub(crate) struct SingleCopyModelCfg {
    pub(crate) client_count: usize,
    pub(crate) server_count: usize,
    pub(crate) network: Network<<SingleCopyActor as Actor>::Msg>,
    /// A deliberate bug, which the tests switch on for the checker to find:
    /// a server answers a read with the register's initial value, not the
    /// one written.
    pub(crate) reads_stale: bool,
}

/// The model of a single-copy register service, its history tested for
/// linearizability.
pub(crate) type SingleCopyModel = ActorModel<
    RegisterActor<SingleCopyActor>,
    SingleCopyModelCfg,
    LinearizabilityTester<Id, Register<Value>>,
>;

impl SingleCopyModelCfg {
    pub(crate) fn into_model(self) -> SingleCopyModel {
        ActorModel::new(
            self.clone(),
            LinearizabilityTester::new(Register::new(Value::default())),
        )
        .actors((0..self.server_count).map(|_| {
            RegisterActor::Server(SingleCopyActor {
                reads_stale: self.reads_stale,
            })
        }))
        .actors((0..self.client_count).map(|_| RegisterActor::Client {
            put_count: 1,
            server_count: self.server_count,
        }))
        .init_network(self.network)
        .property(Expectation::Always, "linearizable", |_, state| {
            state.history().serialized_history().is_some()
        })
        .property(Expectation::Sometimes, "value chosen", |_, state| {
            state.network().iter_deliverable().any(|env| {
                    matches!(env.msg(), RegisterMsg::GetOk(_, value) if *value != Value::default())
                })
        })
        .record_msg_in(RegisterMsg::record_returns)
        .record_msg_out(RegisterMsg::record_invocations)
    }
}

/// Runs the subcommand of `args`: `check [CLIENT_COUNT] [NETWORK]`.
pub(crate) fn run(args: &[String]) {
    let client_count = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(2);
    let network = args
        .get(2)
        .and_then(|a| a.parse().ok())
        .unwrap_or_else(|| Network::new_unordered_nonduplicating([]));
    match args.first().map(String::as_str) {
        Some("check") => {
            println!("Model checking a single-copy register with {client_count} clients.");
            let _checker = SingleCopyModelCfg {
                client_count,
                server_count: 1,
                network,
                reads_stale: false,
            }
            .into_model()
            .checker()
            .threads(thread_count())
            .spawn_dfs()
            .report(&mut WriteReporter::new(&mut std::io::stdout()));
        }
        _ => {
            println!("USAGE:");
            println!("  ./single-copy-register check [CLIENT_COUNT] [NETWORK]");
            println!(
                "NETWORK: {}",
                Network::<<SingleCopyActor as Actor>::Msg>::names().join(" | ")
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args);
}
