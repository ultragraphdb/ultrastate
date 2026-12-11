// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Provides a linearizable register "shared memory" abstraction that can serve requests as long as
//! a quorum of actors is available  (e.g. 3 of 5). This code is based on the algorithm described
//! in "[Sharing Memory Robustly in Message-Passing
//! Systems](https://doi.org/10.1145/200836.200869)" by Attiya, Bar-Noy, and Dolev. "ABD" in the
//! types refers to the author names.
//!
//! For a succinct overview of the algorithm, I recommend:
//! http://muratbuffalo.blogspot.com/2012/05/replicatedfault-tolerant-atomic-storage.html

use std::borrow::Cow;
use ultrastate_sweep::{
    majority, model_peers, Actor, ActorModel, Expectation, HashableHashMap, HashableHashSet, Id,
    LinearizabilityTester, Model, Network, Out, Register, RegisterActor, RegisterMsg,
    WriteReporter,
};

/// The threads to check on: as many as the machine runs at once.
fn thread_count() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}

type LogicalClock = u64;
type RequestId = u64;
type Seq = (LogicalClock, Id);
type Value = char;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum AbdMsg {
    Query(RequestId),
    AckQuery(RequestId, Seq, Value),
    Record(RequestId, Seq, Value),
    AckRecord(RequestId),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct AbdState {
    seq: Seq,
    val: Value,
    phase: Option<AbdPhase>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum AbdPhase {
    Phase1 {
        request_id: RequestId,
        requester_id: Id,
        write: Option<Value>,
        responses: HashableHashMap<Id, (Seq, Value)>,
    },
    Phase2 {
        request_id: RequestId,
        requester_id: Id,
        read: Option<Value>,
        acks: HashableHashSet<Id>,
    },
}

#[derive(Clone)]
pub(crate) struct AbdActor {
    pub(crate) peers: Vec<Id>,
    /// The deliberate bug of [`AbdModelCfg::reads_own_copy`].
    pub(crate) reads_own_copy: bool,
}

type Msg = RegisterMsg<RequestId, Value, AbdMsg>;

impl AbdActor {
    /// The size of a quorum: a majority of the servers.
    fn quorum(&self) -> usize {
        majority(self.peers.len() + 1)
    }

    /// Starts a read, or a write of `write`, for `src`: queries the peers.
    fn start(
        &self,
        id: Id,
        state: &mut Cow<'_, AbdState>,
        src: Id,
        req_id: RequestId,
        write: Option<Value>,
        o: &mut Out<Self>,
    ) {
        o.broadcast(&self.peers, &RegisterMsg::Internal(AbdMsg::Query(req_id)));
        let mut responses = HashableHashMap::default();
        let _previous = responses.insert(id, (state.seq, state.val));
        state.to_mut().phase = Some(AbdPhase::Phase1 {
            request_id: req_id,
            requester_id: src,
            write,
            responses,
        });
    }

    /// Records a peer's answer to the query; with a quorum, records the
    /// value with the highest sequencer (or the one to write) at the peers.
    fn on_ack_query(
        &self,
        id: Id,
        state: &mut Cow<'_, AbdState>,
        src: Id,
        expected: RequestId,
        response: (Seq, Value),
        o: &mut Out<Self>,
    ) {
        if !matches!(state.phase, Some(AbdPhase::Phase1 { request_id, .. }) if request_id == expected)
        {
            return;
        }
        let state = state.to_mut();
        let Some(AbdPhase::Phase1 {
            request_id,
            requester_id,
            write,
            responses,
        }) = &mut state.phase
        else {
            return;
        };
        let _previous = responses.insert(src, response);
        if responses.len() != self.quorum() {
            return;
        }
        // Sequencers are distinct, so the maximum does not depend on the
        // map's iteration order.
        let Some(&(mut seq, highest)) = responses.values().max_by_key(|(seq, _)| *seq) else {
            return;
        };
        let (val, read) = match write.take() {
            Some(val) => {
                seq = (seq.0 + 1, id);
                (val, None)
            }
            None if self.reads_own_copy => (state.val, Some(state.val)),
            None => (highest, Some(highest)),
        };
        o.broadcast(
            &self.peers,
            &RegisterMsg::Internal(AbdMsg::Record(*request_id, seq, val)),
        );
        let (request_id, requester_id) = (*request_id, *requester_id);
        // Record at itself, and acknowledge to itself.
        if seq > state.seq {
            state.seq = seq;
            state.val = val;
        }
        let mut acks = HashableHashSet::default();
        let _inserted = acks.insert(id);
        state.phase = Some(AbdPhase::Phase2 {
            request_id,
            requester_id,
            read,
            acks,
        });
    }

    /// Records a peer's acknowledgement; with a quorum, replies to the
    /// requester.
    fn on_ack_record(
        &self,
        state: &mut Cow<'_, AbdState>,
        src: Id,
        expected: RequestId,
        o: &mut Out<Self>,
    ) {
        if !matches!(state.phase, Some(AbdPhase::Phase2 { request_id, ref acks, .. }) if request_id == expected && !acks.contains(&src))
        {
            return;
        }
        let state = state.to_mut();
        let Some(AbdPhase::Phase2 {
            request_id,
            requester_id,
            read,
            acks,
        }) = &mut state.phase
        else {
            return;
        };
        let _inserted = acks.insert(src);
        if acks.len() == self.quorum() {
            let msg = match read {
                Some(val) => RegisterMsg::GetOk(*request_id, *val),
                None => RegisterMsg::PutOk(*request_id),
            };
            o.send(*requester_id, msg);
            state.phase = None;
        }
    }
}

impl Actor for AbdActor {
    type Msg = Msg;
    type State = AbdState;
    type Timer = ();
    type Random = ();
    type Storage = ();

    fn on_start(
        &self,
        id: Id,
        _storage: &Option<Self::Storage>,
        _o: &mut Out<Self>,
    ) -> Self::State {
        AbdState {
            seq: (0, id),
            val: Value::default(),
            phase: None,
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
        match msg {
            RegisterMsg::Put(req_id, val) => {
                if state.phase.is_none() {
                    self.start(id, state, src, req_id, Some(val), o);
                }
            }
            RegisterMsg::Get(req_id) => {
                if state.phase.is_none() {
                    self.start(id, state, src, req_id, None, o);
                }
            }
            RegisterMsg::Internal(AbdMsg::Query(req_id)) => {
                o.send(
                    src,
                    RegisterMsg::Internal(AbdMsg::AckQuery(req_id, state.seq, state.val)),
                );
            }
            RegisterMsg::Internal(AbdMsg::AckQuery(req_id, seq, val)) => {
                self.on_ack_query(id, state, src, req_id, (seq, val), o);
            }
            RegisterMsg::Internal(AbdMsg::Record(req_id, seq, val)) => {
                o.send(src, RegisterMsg::Internal(AbdMsg::AckRecord(req_id)));
                if seq > state.seq {
                    let state = state.to_mut();
                    state.seq = seq;
                    state.val = val;
                }
            }
            RegisterMsg::Internal(AbdMsg::AckRecord(req_id)) => {
                self.on_ack_record(state, src, req_id, o);
            }
            RegisterMsg::PutOk(_) | RegisterMsg::GetOk(_, _) => {}
        }
    }
}

#[derive(Clone)]
pub(crate) struct AbdModelCfg {
    pub(crate) client_count: usize,
    pub(crate) server_count: usize,
    pub(crate) network: Network<Msg>,
    /// A deliberate bug, which the tests switch on for the checker to find:
    /// a read returns the value of the server asked, not the newest of the
    /// quorum.
    pub(crate) reads_own_copy: bool,
}

/// The model of an ABD register service, its history tested for
/// linearizability.
pub(crate) type AbdModel =
    ActorModel<RegisterActor<AbdActor>, AbdModelCfg, LinearizabilityTester<Id, Register<Value>>>;

impl AbdModelCfg {
    pub(crate) fn into_model(self) -> AbdModel {
        ActorModel::new(
            self.clone(),
            LinearizabilityTester::new(Register::new(Value::default())),
        )
        .actors((0..self.server_count).map(|i| {
            RegisterActor::Server(AbdActor {
                peers: model_peers(i, self.server_count),
                reads_own_copy: self.reads_own_copy,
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
            println!("Model checking a linearizable register with {client_count} clients.");
            let _checker = AbdModelCfg {
                client_count,
                server_count: 3,
                network,
                reads_own_copy: false,
            }
            .into_model()
            .checker()
            .threads(thread_count())
            .spawn_dfs()
            .report(&mut WriteReporter::new(&mut std::io::stdout()));
        }
        _ => {
            println!("USAGE:");
            println!("  ./linearizable-register check [CLIENT_COUNT] [NETWORK]");
            println!("NETWORK: {}", Network::<Msg>::names().join(" | "));
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args);
}
