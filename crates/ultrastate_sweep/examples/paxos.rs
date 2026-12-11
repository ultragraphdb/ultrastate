// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! This is an implementation of Single Decree Paxos, an algorithm that ensures a cluster of
//! servers never disagrees on a value.
//!
//! # The Algorithm
//!
//! The Paxos algorithm is composed of two phases. These are best understood in reverse order.
//!
//! ## Phase 2
//!
//! Phase 2 involves broadcasting a proposal (or a sequence of proposals in the case of
//! Multipaxos). If a quorum accepts a proposal, it is considered "decided" by the cluster even if
//! the leader does not observe that decision, e.g. due to message loss.
//!
//! ## Phase 1
//!
//! Phase 1 solves the more complex problem of leadership handoff by introducing a notion of
//! leadership "terms" and a technique for ensuring new terms are consistent with earlier terms.
//!
//! 1. Each term has a distinct leader. Before proposing values during its term, the
//!    leader broadcasts a message that closes previous terms. Once a quorum replies, the leader
//!    knows that previous leaders are unable to reach new (and possibly contradictory) decisions.
//! 2. The leader also needs to learn the proposal that was decided by previous terms (or sequence
//!    of proposals for Multipaxos), so in their replies, the servers indicate their previously
//!    accepted proposals.
//! 3. The leader cannot be guaranteed to know if a proposal was decided unless it talks with every
//!    server, which undermines the availability of the system, so Paxos leverages a clever trick:
//!    the leader drives the most recent accepted proposal to a quorum (and for Multipaxos it does
//!    this for each index in the sequence of proposals). It only needs to look at the most recent
//!    proposal because any previous leader would have done the same prior to sending its new
//!    proposals.
//! 4. Many optimizations are possible. For example, the leader can skip driving consensus on a
//!    previous proposal if the Phase 1 quorum already agrees or the leader observes auxiliary
//!    state from which it can infer agreement. The latter optimizations are particularly important
//!    for Multipaxos.
//!
//! ## Leadership Terms
//!
//! It is safe to start a new term at any time.
//!
//! In Multipaxos, a term is typically maintained until the leader times out (as observed by a
//! peer), allowing that leader to propose a sequence of values while (1) avoiding contention
//! and (2) only paying the cost of a single message round trip for each proposal.
//!
//! In contrast, with Single Decree Paxos, a term is typically coupled to the life of a client
//! request, so each client request gets a new term. This can result in contention if many values
//! are proposed in parallel, but the following implementation follows this approach to match how
//! the algorithm is typically described.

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

type Round = u32;
type Ballot = (Round, Id);
type Proposal = (RequestId, Id, Value);
type RequestId = u64;
type Value = char;

#[derive(Clone, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub(crate) enum PaxosMsg {
    Prepare {
        ballot: Ballot,
    },
    Prepared {
        ballot: Ballot,
        last_accepted: Option<(Ballot, Proposal)>,
    },

    Accept {
        ballot: Ballot,
        proposal: Proposal,
    },
    Accepted {
        ballot: Ballot,
    },

    Decided {
        ballot: Ballot,
        proposal: Proposal,
    },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct PaxosState {
    // shared state
    ballot: Ballot,

    // leader state
    proposal: Option<Proposal>,
    prepares: HashableHashMap<Id, Option<(Ballot, Proposal)>>,
    accepts: HashableHashSet<Id>,

    // acceptor state
    accepted: Option<(Ballot, Proposal)>,
    is_decided: bool,
}

#[derive(Clone)]
pub(crate) struct PaxosActor {
    peer_ids: Vec<Id>,
    /// The deliberate bug of [`PaxosModelCfg::accepts_below_promise`].
    accepts_below_promise: bool,
}

type Msg = RegisterMsg<RequestId, Value, PaxosMsg>;

impl PaxosActor {
    /// The size of a quorum: a majority of the servers.
    fn quorum(&self) -> usize {
        majority(self.peer_ids.len() + 1)
    }

    /// A client's write starts a term led by this server.
    fn on_put(
        &self,
        id: Id,
        state: &mut PaxosState,
        src: Id,
        request_id: RequestId,
        value: Value,
        o: &mut Out<Self>,
    ) {
        state.proposal = Some((request_id, src, value));
        state.prepares = HashableHashMap::default();
        state.accepts = HashableHashSet::default();
        // Simulate `Prepare` self-send.
        state.ballot = (state.ballot.0 + 1, id);
        // Simulate `Prepared` self-send.
        let _previous = state.prepares.insert(id, state.accepted);
        o.broadcast(
            &self.peer_ids,
            &RegisterMsg::Internal(PaxosMsg::Prepare {
                ballot: state.ballot,
            }),
        );
    }

    /// With a quorum of `Prepared`, asks the peers to accept the proposal
    /// accepted in the latest term, or else the client's.
    fn on_prepared(
        &self,
        id: Id,
        state: &mut PaxosState,
        src: Id,
        ballot: Ballot,
        last_accepted: Option<(Ballot, Proposal)>,
        o: &mut Out<Self>,
    ) {
        let _previous = state.prepares.insert(src, last_accepted);
        if state.prepares.len() != self.quorum() {
            return;
        }
        // Leadership handoff: the `Prepare`s closed the earlier terms, and a
        // decision of an earlier term is accepted by a member of any quorum,
        // so the proposal accepted in the latest term must be driven, if any.
        // Its leader drove the latest before it, so earlier ones either match
        // it or never reached a quorum.
        let latest = state.prepares.values().max().copied().flatten();
        let Some(proposal) = latest.map(|(_, p)| p).or(state.proposal) else {
            return;
        };
        state.proposal = Some(proposal);
        // Simulate `Accept` self-send.
        state.accepted = Some((ballot, proposal));
        // Simulate `Accepted` self-send.
        let _inserted = state.accepts.insert(id);
        o.broadcast(
            &self.peer_ids,
            &RegisterMsg::Internal(PaxosMsg::Accept { ballot, proposal }),
        );
    }

    /// With a quorum of `Accepted`, the proposal is decided.
    fn on_accepted(&self, state: &mut PaxosState, src: Id, ballot: Ballot, o: &mut Out<Self>) {
        let _inserted = state.accepts.insert(src);
        if state.accepts.len() != self.quorum() {
            return;
        }
        let Some(proposal) = state.proposal else {
            return;
        };
        state.is_decided = true;
        o.broadcast(
            &self.peer_ids,
            &RegisterMsg::Internal(PaxosMsg::Decided { ballot, proposal }),
        );
        let (request_id, requester_id, _) = proposal;
        o.send(requester_id, RegisterMsg::PutOk(request_id));
    }

    /// A decided server answers reads with the value decided, and ignores
    /// all else. It answers no read while undecided: a decision may be
    /// pending elsewhere.
    fn on_decided_msg(state: &PaxosState, src: Id, msg: &Msg, o: &mut Out<Self>) {
        if let (RegisterMsg::Get(request_id), Some((_, (_, _, value)))) = (msg, state.accepted) {
            o.send(src, RegisterMsg::GetOk(*request_id, value));
        }
    }
}

impl Actor for PaxosActor {
    type Msg = Msg;
    type State = PaxosState;
    type Timer = ();
    type Random = ();
    type Storage = ();

    fn name(&self) -> String {
        "Paxos Server".to_owned()
    }

    fn on_start(
        &self,
        _id: Id,
        _storage: &Option<Self::Storage>,
        _o: &mut Out<Self>,
    ) -> Self::State {
        PaxosState {
            ballot: (0, Id::from(0)),
            proposal: None,
            prepares: HashableHashMap::default(),
            accepts: HashableHashSet::default(),
            accepted: None,
            is_decided: false,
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
        if state.is_decided {
            Self::on_decided_msg(state, src, &msg, o);
            return;
        }
        match msg {
            RegisterMsg::Put(request_id, value) => {
                if state.proposal.is_none() {
                    self.on_put(id, state.to_mut(), src, request_id, value, o);
                }
            }
            RegisterMsg::Internal(PaxosMsg::Prepare { ballot }) => {
                if state.ballot < ballot {
                    state.to_mut().ballot = ballot;
                    let last_accepted = state.accepted;
                    o.send(
                        src,
                        RegisterMsg::Internal(PaxosMsg::Prepared {
                            ballot,
                            last_accepted,
                        }),
                    );
                }
            }
            RegisterMsg::Internal(PaxosMsg::Prepared {
                ballot,
                last_accepted,
            }) => {
                if ballot == state.ballot {
                    self.on_prepared(id, state.to_mut(), src, ballot, last_accepted, o);
                }
            }
            RegisterMsg::Internal(PaxosMsg::Accept { ballot, proposal }) => {
                if state.ballot <= ballot || self.accepts_below_promise {
                    let state = state.to_mut();
                    state.ballot = ballot;
                    state.accepted = Some((ballot, proposal));
                    o.send(src, RegisterMsg::Internal(PaxosMsg::Accepted { ballot }));
                }
            }
            RegisterMsg::Internal(PaxosMsg::Accepted { ballot }) => {
                if ballot == state.ballot {
                    self.on_accepted(state.to_mut(), src, ballot, o);
                }
            }
            RegisterMsg::Internal(PaxosMsg::Decided { ballot, proposal }) => {
                let state = state.to_mut();
                state.ballot = ballot;
                state.accepted = Some((ballot, proposal));
                state.is_decided = true;
            }
            RegisterMsg::Get(_) | RegisterMsg::PutOk(_) | RegisterMsg::GetOk(_, _) => {}
        }
    }
}

#[derive(Clone)]
pub(crate) struct PaxosModelCfg {
    pub(crate) client_count: usize,
    pub(crate) server_count: usize,
    pub(crate) network: Network<Msg>,
    /// A deliberate bug, which the tests switch on for the checker to find:
    /// an acceptor accepts a proposal of a ballot below the one it promised.
    pub(crate) accepts_below_promise: bool,
}

/// The model of a Paxos register service, its history tested for
/// linearizability.
pub(crate) type PaxosModel = ActorModel<
    RegisterActor<PaxosActor>,
    PaxosModelCfg,
    LinearizabilityTester<Id, Register<Value>>,
>;

impl PaxosModelCfg {
    pub(crate) fn into_model(self) -> PaxosModel {
        ActorModel::new(
            self.clone(),
            LinearizabilityTester::new(Register::new(Value::default())),
        )
        .actors((0..self.server_count).map(|i| {
            RegisterActor::Server(PaxosActor {
                peer_ids: model_peers(i, self.server_count),
                accepts_below_promise: self.accepts_below_promise,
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

/// Runs the subcommand of `args`: `check [CLIENT_COUNT] [NETWORK]` (or
/// `check-bfs`), or `check-dfs [CLIENT_COUNT] [NETWORK]`.
pub(crate) fn run(args: &[String]) {
    let client_count = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(2);
    let network = args
        .get(2)
        .and_then(|a| a.parse().ok())
        .unwrap_or_else(|| Network::new_unordered_nonduplicating([]));
    let builder = || {
        PaxosModelCfg {
            client_count,
            server_count: 3,
            network: network.clone(),
            accepts_below_promise: false,
        }
        .into_model()
        .checker()
        .threads(thread_count())
    };
    match args.first().map(String::as_str) {
        Some("check" | "check-bfs") => {
            println!("Model checking Single Decree Paxos with {client_count} clients.");
            let _checker = builder()
                .spawn_bfs()
                .report(&mut WriteReporter::new(&mut std::io::stdout()));
        }
        Some("check-dfs") => {
            println!("Model checking Single Decree Paxos with {client_count} clients.");
            let _checker = builder()
                .spawn_dfs()
                .report(&mut WriteReporter::new(&mut std::io::stdout()));
        }
        _ => {
            println!("USAGE:");
            println!("  ./paxos check-bfs [CLIENT_COUNT] [NETWORK]");
            println!("  ./paxos check-dfs [CLIENT_COUNT] [NETWORK]");
            println!("NETWORK: {}", Network::<Msg>::names().join(" | "));
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args);
}
