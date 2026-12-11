// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Raft's leader election and log replication: each server broadcasts its
//! id as a log entry, and the properties check that at most one leader is
//! elected in a term and that no two servers apply different entries at an
//! index.
//!
//! Terms grow without end, so a check ends at its depth bound, and says so.

use std::borrow::Cow;
use std::cmp::min;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use ultrastate_sweep::{
    model_timeout, Actor, ActorModel, Expectation, Id, Model, Network, Out, WriteReporter,
};

/// The threads to check on: as many as the machine runs at once.
fn thread_count() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}

#[derive(PartialEq, Hash, Eq, Clone, Debug, PartialOrd, Ord)]
pub(crate) enum Role {
    Follower,
    Candidate,
    Leader,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct LogEntry {
    term: usize,
    payload: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NodeState {
    pub(crate) id: usize,
    pub(crate) current_term: usize,
    pub(crate) voted_for: Option<usize>,
    pub(crate) log: Vec<LogEntry>,
    pub(crate) commit_length: usize,
    pub(crate) current_role: Role,
    pub(crate) current_leader: Option<usize>,
    pub(crate) votes_received: HashSet<usize>,
    pub(crate) sent_length: Vec<usize>,
    pub(crate) acked_length: Vec<usize>,
    pub(crate) delivered_messages: Vec<Vec<u8>>,
    pub(crate) buffer: Vec<Vec<u8>>,
}

impl Hash for NodeState {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
        self.current_term.hash(state);
        self.voted_for.hash(state);
        self.log.hash(state);
        self.commit_length.hash(state);
        self.current_role.hash(state);
        self.current_leader.hash(state);
        // Sorted, so that the hash does not depend on the set's order.
        let mut votes_received: Vec<usize> = self.votes_received.iter().copied().collect();
        votes_received.sort_unstable();
        votes_received.hash(state);
        self.sent_length.hash(state);
        self.acked_length.hash(state);
    }
}

impl NodeState {
    pub(crate) fn new(id: usize, peers_len: usize) -> Self {
        Self {
            id,
            current_term: 0,
            voted_for: None,
            log: vec![],
            commit_length: 0,
            current_role: Role::Follower,
            current_leader: None,
            votes_received: HashSet::new(),
            sent_length: vec![0; peers_len],
            acked_length: vec![0; peers_len],
            delivered_messages: vec![],
            buffer: vec![],
        }
    }

    /// The term of the last entry of the log, 0 if it is empty.
    fn last_term(&self) -> usize {
        self.log.last().map_or(0, |entry| entry.term)
    }

    /// Steps down to follower of `term`, a later term than its own.
    fn step_down(&mut self, term: usize) {
        self.current_term = term;
        self.current_role = Role::Follower;
        self.voted_for = None;
    }
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct LogRequestArgs {
    pub(crate) leader_id: usize,
    pub(crate) term: usize,
    pub(crate) prefix_len: usize,
    pub(crate) prefix_term: usize,
    pub(crate) leader_commit: usize,
    pub(crate) suffix: Vec<LogEntry>,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct LogResponseArgs {
    pub(crate) follower: usize,
    pub(crate) term: usize,
    pub(crate) ack: usize,
    pub(crate) success: bool,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct VoteRequestArgs {
    pub(crate) cid: usize,
    pub(crate) cterm: usize,
    pub(crate) clog_length: usize,
    pub(crate) clog_term: usize,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct VoteResponseArgs {
    pub(crate) voter_id: usize,
    pub(crate) term: usize,
    pub(crate) granted: bool,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum RaftMessage {
    VoteRequest(VoteRequestArgs),
    VoteResponse(VoteResponseArgs),
    LogRequest(LogRequestArgs),
    LogResponse(LogResponseArgs),
    Broadcast(Vec<u8>),
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum RaftTimer {
    ElectionTimeout,
    ReplicationTimeout,
}

pub(crate) struct RaftActor {
    pub(crate) peer_ids: Vec<usize>,
    /// The deliberate bug of [`RaftModelCfg::votes_twice`].
    pub(crate) votes_twice: bool,
}

impl RaftActor {
    /// The votes or acknowledgements that make a majority.
    fn quorum(&self) -> usize {
        (self.peer_ids.len() + 1).div_ceil(2)
    }

    fn on_vote_request(&self, state: &mut NodeState, args: &VoteRequestArgs, o: &mut Out<Self>) {
        if args.cterm > state.current_term {
            state.step_down(args.cterm);
        }
        let last_term = state.last_term();
        let log_ok = args.clog_term > last_term
            || (args.clog_term == last_term && args.clog_length >= state.log.len());
        let granted = args.cterm == state.current_term
            && log_ok
            && (self.votes_twice || state.voted_for.is_none_or(|voted| voted == args.cid));
        if granted {
            state.voted_for = Some(args.cid);
        }
        let msg = VoteResponseArgs {
            voter_id: state.id,
            term: state.current_term,
            granted,
        };
        o.send(Id::from(args.cid), RaftMessage::VoteResponse(msg));
    }

    fn on_vote_response(&self, state: &mut NodeState, args: &VoteResponseArgs, o: &mut Out<Self>) {
        if state.current_role == Role::Candidate && args.term == state.current_term && args.granted
        {
            let _inserted = state.votes_received.insert(args.voter_id);
            if state.votes_received.len() >= self.quorum() {
                state.current_role = Role::Leader;
                state.current_leader = Some(state.id);
                Self::try_drain_buffer(state, o);
                for i in 0..self.peer_ids.len() {
                    if i != state.id {
                        state.sent_length[i] = state.log.len();
                        state.acked_length[i] = 0;
                    }
                }
                self.handle_replicate_log(state, o);
            }
        } else if args.term > state.current_term {
            state.step_down(args.term);
            o.set_timer(RaftTimer::ElectionTimeout, model_timeout());
        }
    }

    fn on_log_request(state: &mut NodeState, args: LogRequestArgs, o: &mut Out<Self>) {
        if args.term > state.current_term {
            state.current_term = args.term;
            state.voted_for = None;
            o.set_timer(RaftTimer::ElectionTimeout, model_timeout());
        }
        if args.term == state.current_term {
            state.current_role = Role::Follower;
            state.current_leader = Some(args.leader_id);
            Self::try_drain_buffer(state, o);
            o.set_timer(RaftTimer::ElectionTimeout, model_timeout());
        }
        let log_ok = (state.log.len() >= args.prefix_len)
            && (args.prefix_len == 0 || state.log[args.prefix_len - 1].term == args.prefix_term);
        let mut ack = 0;
        let mut success = false;
        if args.term == state.current_term && log_ok {
            ack = args.prefix_len + args.suffix.len();
            Self::append_entries(state, args.prefix_len, args.leader_commit, args.suffix);
            success = true;
        }
        let msg = LogResponseArgs {
            follower: state.id,
            term: state.current_term,
            ack,
            success,
        };
        o.send(Id::from(args.leader_id), RaftMessage::LogResponse(msg));
    }

    fn on_log_response(&self, state: &mut NodeState, args: &LogResponseArgs, o: &mut Out<Self>) {
        if args.term == state.current_term && state.current_role == Role::Leader {
            if args.success && args.ack >= state.acked_length[args.follower] {
                state.sent_length[args.follower] = args.ack;
                state.acked_length[args.follower] = args.ack;
                self.commit_log_entries(state);
            } else if state.sent_length[args.follower] > 0 {
                state.sent_length[args.follower] -= 1;
                Self::replicate_log(state, state.id, args.follower, o);
            }
        } else if args.term > state.current_term {
            state.step_down(args.term);
            o.set_timer(RaftTimer::ElectionTimeout, model_timeout());
        }
    }

    fn on_broadcast(&self, state: &mut NodeState, payload: Vec<u8>, o: &mut Out<Self>) {
        if state.current_role == Role::Leader {
            state.log.push(LogEntry {
                term: state.current_term,
                payload,
            });
            let id = state.id;
            state.acked_length[id] = state.log.len();
            self.handle_replicate_log(state, o);
        } else if let Some(leader) = state.current_leader {
            o.send(Id::from(leader), RaftMessage::Broadcast(payload));
        } else {
            state.buffer.push(payload);
        }
    }

    fn start_election(&self, state: &mut NodeState, o: &mut Out<Self>) {
        if state.current_role == Role::Leader {
            return;
        }
        let id = state.id;
        state.current_term += 1;
        state.voted_for = Some(id);
        state.current_role = Role::Candidate;
        state.votes_received.clear();
        let _inserted = state.votes_received.insert(id);
        let msg = VoteRequestArgs {
            cid: id,
            cterm: state.current_term,
            clog_length: state.log.len(),
            clog_term: state.last_term(),
        };
        for i in (0..self.peer_ids.len()).filter(|i| *i != id) {
            o.send(Id::from(i), RaftMessage::VoteRequest(msg.clone()));
        }
    }

    fn handle_replicate_log(&self, state: &NodeState, o: &mut Out<Self>) {
        if state.current_role != Role::Leader {
            return;
        }
        for i in (0..self.peer_ids.len()).filter(|i| *i != state.id) {
            Self::replicate_log(state, state.id, i, o);
        }
    }

    fn replicate_log(state: &NodeState, leader_id: usize, follower_id: usize, o: &mut Out<Self>) {
        let prefix_len = state.sent_length[follower_id];
        let prefix_term = if prefix_len > 0 {
            state.log[prefix_len - 1].term
        } else {
            0
        };
        let msg = LogRequestArgs {
            leader_id,
            term: state.current_term,
            prefix_len,
            prefix_term,
            leader_commit: state.commit_length,
            suffix: state.log[prefix_len..].to_vec(),
        };
        o.send(Id::from(follower_id), RaftMessage::LogRequest(msg));
    }

    fn append_entries(
        state: &mut NodeState,
        prefix_len: usize,
        leader_commit: usize,
        suffix: Vec<LogEntry>,
    ) {
        if !suffix.is_empty() && state.log.len() > prefix_len {
            let index = min(state.log.len(), prefix_len + suffix.len()) - 1;
            if state.log[index].term != suffix[index - prefix_len].term {
                state.log.truncate(prefix_len);
            }
        }
        if prefix_len + suffix.len() > state.log.len() {
            let start = state.log.len() - prefix_len;
            state.log.extend(suffix.into_iter().skip(start));
        }
        if leader_commit > state.commit_length {
            for i in state.commit_length..leader_commit {
                let payload = state.log[i].payload.clone();
                state.delivered_messages.push(payload);
            }
            state.commit_length = leader_commit;
        }
    }

    fn commit_log_entries(&self, state: &mut NodeState) {
        let min_acks = self.quorum();
        let mut ready_max = 0;
        for i in state.commit_length + 1..state.log.len() + 1 {
            if Self::acks(&state.acked_length, i) >= min_acks {
                ready_max = i;
            }
        }
        if ready_max > 0 && state.log[ready_max - 1].term == state.current_term {
            for i in state.commit_length..ready_max {
                let payload = state.log[i].payload.clone();
                state.delivered_messages.push(payload);
            }
            state.commit_length = ready_max;
        }
    }

    fn acks(acked_length: &[usize], length: usize) -> usize {
        acked_length.iter().filter(|ack| **ack >= length).count()
    }

    fn try_drain_buffer(state: &mut NodeState, o: &mut Out<Self>) {
        if state.current_role == Role::Leader {
            for payload in state.buffer.drain(..) {
                o.send(Id::from(state.id), RaftMessage::Broadcast(payload));
            }
        }
    }
}

impl Actor for RaftActor {
    type Msg = RaftMessage;
    type State = NodeState;
    type Timer = RaftTimer;
    type Random = ();
    type Storage = ();

    fn on_start(&self, id: Id, _storage: &Option<Self::Storage>, o: &mut Out<Self>) -> Self::State {
        o.set_timer(RaftTimer::ElectionTimeout, model_timeout());
        o.set_timer(RaftTimer::ReplicationTimeout, model_timeout());
        let id = usize::from(id);
        // Broadcast a message: the id of the actor.
        o.send(
            Id::from(id),
            RaftMessage::Broadcast(id.to_string().into_bytes()),
        );
        NodeState::new(id, self.peer_ids.len())
    }

    fn on_msg(
        &self,
        _id: Id,
        state: &mut Cow<'_, Self::State>,
        _src: Id,
        msg: Self::Msg,
        o: &mut Out<Self>,
    ) {
        let state = state.to_mut();
        match msg {
            RaftMessage::VoteRequest(args) => self.on_vote_request(state, &args, o),
            RaftMessage::VoteResponse(args) => self.on_vote_response(state, &args, o),
            RaftMessage::LogRequest(args) => Self::on_log_request(state, args, o),
            RaftMessage::LogResponse(args) => self.on_log_response(state, &args, o),
            RaftMessage::Broadcast(payload) => self.on_broadcast(state, payload, o),
        }
    }

    fn on_timeout(
        &self,
        _id: Id,
        state: &mut Cow<'_, Self::State>,
        timer: &Self::Timer,
        o: &mut Out<Self>,
    ) {
        let state = state.to_mut();
        match timer {
            RaftTimer::ElectionTimeout => self.start_election(state, o),
            RaftTimer::ReplicationTimeout => self.handle_replicate_log(state, o),
        }
    }
}

#[derive(Clone)]
pub(crate) struct RaftModelCfg {
    pub(crate) server_count: usize,
    pub(crate) network: Network<<RaftActor as Actor>::Msg>,
    /// A deliberate bug, which the tests switch on for the checker to find:
    /// a server grants its vote in a term in which it voted for another.
    pub(crate) votes_twice: bool,
}

/// Whether no two servers applied different entries at an index.
fn state_machine_safe(states: &[std::sync::Arc<NodeState>]) -> bool {
    let Some(longest) = states.iter().max_by_key(|s| s.delivered_messages.len()) else {
        return true;
    };
    longest
        .delivered_messages
        .iter()
        .enumerate()
        .all(|(i, applied)| {
            states.iter().all(|s| {
                s.delivered_messages
                    .get(i)
                    .is_none_or(|other| other == applied)
            })
        })
}

impl RaftModelCfg {
    pub(crate) fn into_model(self) -> ActorModel<RaftActor, Self> {
        let peers: Vec<usize> = (0..self.server_count).collect();
        ActorModel::new(self.clone(), ())
            .max_crashes((self.server_count - 1) / 2)
            .actors((0..self.server_count).map(|_| RaftActor {
                peer_ids: peers.clone(),
                votes_twice: self.votes_twice,
            }))
            .init_network(self.network)
            .property(Expectation::Sometimes, "Election Liveness", |_, state| {
                state
                    .actor_states()
                    .iter()
                    .any(|s| s.current_role == Role::Leader)
            })
            .property(Expectation::Sometimes, "Log Liveness", |_, state| {
                state.actor_states().iter().any(|s| s.commit_length > 0)
            })
            .property(Expectation::Always, "Election Safety", |_, state| {
                // At most one leader is elected in a term.
                let mut leaders_term = HashSet::new();
                state
                    .actor_states()
                    .iter()
                    .filter(|s| s.current_role == Role::Leader)
                    .all(|s| leaders_term.insert(s.current_term))
            })
            .property(Expectation::Always, "State Machine Safety", |_, state| {
                // A server that applied an entry at an index: no other
                // applies a different entry at that index.
                state_machine_safe(state.actor_states())
            })
    }
}

/// Runs the subcommand of `args`: `check [SERVER_COUNT] [DEPTH] [NETWORK]`.
pub(crate) fn run(args: &[String]) {
    let server_count = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(3);
    let depth = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(10);
    let network = args
        .get(3)
        .and_then(|a| a.parse().ok())
        .unwrap_or_else(|| Network::new_unordered_nonduplicating([]));
    match args.first().map(String::as_str) {
        Some("check") => {
            println!("Model checking Raft with {server_count} servers to depth {depth}.");
            let _checker = RaftModelCfg {
                server_count,
                network,
                votes_twice: false,
            }
            .into_model()
            .checker()
            .max_depth(depth)
            .threads(thread_count())
            .spawn_bfs()
            .report(&mut WriteReporter::new(&mut std::io::stdout()));
        }
        _ => {
            println!("USAGE:");
            println!("  ./raft check [SERVER_COUNT] [DEPTH] [NETWORK]");
            println!(
                "NETWORK: {}",
                Network::<<RaftActor as Actor>::Msg>::names().join(" | ")
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args);
}
