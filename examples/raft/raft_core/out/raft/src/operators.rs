// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 e891ee3def9bf4a715aa18537f6bb43b2f031e8c9d09d72b254990c6f2d9e2ca

//! The operators of RaftServer.tla that `step` and `init_node` call.

use crate::{
    at, bit, card, narrow, witness, EntrySeq1, EntrySeq2, IndexTermValueSet, Message, MessageCase,
    MessageSeq2, MessageSet, Node, NodeOut, Role, Set, TermIndexTermValueSet, INDEX, MAX_LOG, N,
    NIL, SERVER, VALUE,
};

/// From `IsMajority` (RaftServer.tla:71).
pub(crate) fn is_majority(q: Set) -> bool {
    (2 * card(q)) > N
}

/// From `Promote` (RaftServer.tla:101).
pub(crate) fn promote(s: Node) -> Node {
    if (s.state == Role::Candidate) && is_majority(s.votes_granted) {
        {
            let mut r = s;
            r.state = Role::Leader;
            r.votes_granted = 0;
            r.next_index = SERVER.map(|_| narrow(s.log.len() + 1));
            r.match_index = SERVER.map(|_| narrow(0));
            r
        }
    } else {
        s
    }
}

/// From `Other` (RaftServer.tla:74).
pub(crate) fn other(me: i32, i: i32) -> i32 {
    if i <= me {
        i - 1
    } else {
        i
    }
}

/// From `LastTerm` (RaftServer.tla:76).
pub(crate) fn last_term(log: EntrySeq2) -> i32 {
    if log == EntrySeq2::EMPTY {
        0
    } else {
        i32::from(log.item(log.len()).term)
    }
}

/// From `RequestVote` (RaftServer.tla:123).
pub(crate) fn request_vote(s: Node, p: i32) -> Message {
    Message(MessageCase::RequestVote {
        to: narrow(p),
        term: s.current_term,
        candidate_id: s.me,
        last_log_index: narrow(s.log.len()),
        last_log_term: narrow(last_term(s.log)),
    })
}

/// From `Quiet` (RaftServer.tla:84).
pub(crate) fn quiet(s: Node) -> NodeOut {
    NodeOut {
        node: s,
        out: MessageSeq2::EMPTY,
    }
}

/// From `Follow` (RaftServer.tla:88).
pub(crate) fn follow(s: Node) -> Node {
    let mut r = s;
    r.state = Role::Follower;
    r.votes_granted = 0;
    r.next_index = SERVER.map(|_| narrow(1));
    r.match_index = SERVER.map(|_| narrow(0));
    r
}

/// From `UpdateTerm` (RaftServer.tla:94).
pub(crate) fn update_term(s: Node, t: i32) -> Node {
    if t > i32::from(s.current_term) {
        {
            let mut r = follow(s);
            r.current_term = narrow(t);
            r.voted_for = narrow(NIL);
            r
        }
    } else {
        s
    }
}

/// From `UpToDate` (RaftServer.tla:80).
pub(crate) fn up_to_date(last_term_value: i32, last_index: i32, log: EntrySeq2) -> bool {
    (last_term_value > last_term(log))
        || ((last_term_value == last_term(log)) && (last_index >= log.len()))
}

/// From `Send` (RaftServer.tla:85).
pub(crate) fn send(s: Node, m: Message) -> NodeOut {
    NodeOut {
        node: s,
        out: MessageSeq2::EMPTY.push(m),
    }
}

/// From `AppendEntries` (RaftServer.tla:130).
pub(crate) fn append_entries(s: Node, p: i32) -> Message {
    let prev = i32::from(at(&s.next_index, p)) - 1;
    let last = if prev < s.log.len() { prev + 1 } else { prev };
    Message(MessageCase::AppendEntries {
        to: narrow(p),
        term: s.current_term,
        leader_id: s.me,
        prev_log_index: narrow(prev),
        prev_log_term: narrow(if (prev >= 1) && (prev <= s.log.len()) {
            i32::from(s.log.item(prev).term)
        } else {
            0
        }),
        entries: if prev < s.log.len() {
            EntrySeq1::EMPTY.push(s.log.item(prev + 1))
        } else {
            EntrySeq1::EMPTY
        },
        leader_commit: narrow(if i32::from(s.commit_index) < last {
            i32::from(s.commit_index)
        } else {
            last
        }),
    })
}

/// From `Lead` (RaftServer.tla:141).
pub(crate) fn lead(s: Node) -> NodeOut {
    if s.state == Role::Leader {
        NodeOut {
            node: s,
            out: MessageSeq2::from_fn(N - 1, |i| append_entries(s, other(i32::from(s.me), i))),
        }
    } else {
        quiet(s)
    }
}

/// From `CanCommit` (RaftServer.tla:110).
pub(crate) fn can_commit(s: Node, i: i32) -> bool {
    (i > i32::from(s.commit_index))
        && (i <= s.log.len())
        && (i32::from(s.log.item(i).term) == i32::from(s.current_term))
        && is_majority(
            bit(i32::from(s.me))
                | SERVER
                    .iter()
                    .copied()
                    .filter(|&q| i32::from(at(&s.match_index, q)) >= i)
                    .fold(0, |acc, x| acc | bit(x)),
        )
}

/// From `AdvanceCommit` (RaftServer.tla:117).
pub(crate) fn advance_commit(s: Node) -> Node {
    if INDEX.iter().copied().any(|i| can_commit(s, i)) {
        {
            let mut r = s;
            r.commit_index = narrow(witness(INDEX.iter().copied().find(|&i| {
                can_commit(s, i) && INDEX.iter().copied().all(|j| !can_commit(s, j) || (j <= i))
            })));
            r
        }
    } else {
        s
    }
}

/// From `AppendEntriesResponse` (RaftServer.tla:146).
pub(crate) fn append_entries_response(s: Node, leader: i32, ok: bool, match_value: i32) -> Message {
    Message(MessageCase::AppendEntriesResponse {
        to: narrow(leader),
        from: s.me,
        term: s.current_term,
        success: ok,
        match_index: narrow(match_value),
    })
}

/// From `Matches` (RaftServer.tla:152).
pub(crate) fn matches(log: EntrySeq2, prev: i32, prev_term: i32, entries: EntrySeq1) -> bool {
    ((prev + entries.len()) <= MAX_LOG)
        && ((prev == 0) || ((prev <= log.len()) && (i32::from(log.item(prev).term) == prev_term)))
}

/// From `Merge` (RaftServer.tla:159).
pub(crate) fn merge(log: EntrySeq2, prev: i32, entries: EntrySeq1) -> EntrySeq2 {
    if entries == EntrySeq1::EMPTY {
        log
    } else {
        if (prev < log.len())
            && (i32::from(log.item(prev + 1).term) == i32::from(entries.item(1).term))
        {
            log
        } else {
            EntrySeq2::from_fn(prev, |j| log.item(j)).push(entries.item(1))
        }
    }
}

/// From `InitNode` (RaftServer.tla:66).
#[must_use]
pub fn init_node(p: i32) -> Node {
    Node {
        me: narrow(p),
        current_term: narrow(0),
        voted_for: narrow(NIL),
        log: EntrySeq2::EMPTY,
        state: Role::Follower,
        commit_index: narrow(0),
        votes_granted: 0,
        next_index: SERVER.map(|_| narrow(1)),
        match_index: SERVER.map(|_| narrow(0)),
    }
}

/// From `LogOf` (RaftCluster.tla:45), as `TermIndexTermValueSet`.
pub(crate) fn log_of_term_index_term_value_set(s: Node) -> TermIndexTermValueSet {
    (1..=s.log.len()).fold(TermIndexTermValueSet::EMPTY, |acc, i| {
        acc.with((
            i32::from(s.current_term),
            i,
            i32::from(s.log.item(i).term),
            i32::from(s.log.item(i).val),
        ))
    })
}

/// From `NewlyApplied` (RaftCluster.tla:60), as `IndexTermValueSet`.
pub(crate) fn newly_applied_index_term_value_set(old: Node, new: Node) -> IndexTermValueSet {
    ((i32::from(old.commit_index) + 1)..=i32::from(new.commit_index)).fold(
        IndexTermValueSet::EMPTY,
        |acc, i| {
            acc.with((
                i,
                i32::from(new.log.item(i).term),
                i32::from(new.log.item(i).val),
            ))
        },
    )
}

/// From `Ack` (RaftCluster.tla:38).
pub(crate) fn ack(l: i32, q: i32, t: i32, k: i32) -> Message {
    Message(MessageCase::AppendEntriesResponse {
        to: narrow(l),
        from: narrow(q),
        term: narrow(t),
        success: true,
        match_index: narrow(k),
    })
}

/// From `Replicated` (RaftCluster.tla:50).
pub(crate) fn replicated(logs: TermIndexTermValueSet, msgs: MessageSet, t: i32, k: i32) -> bool {
    VALUE.iter().copied().any(|v| logs.contains((t, k, t, v)))
        && SERVER.iter().copied().any(|l| {
            is_majority(
                bit(l)
                    | SERVER
                        .iter()
                        .copied()
                        .filter(|&q| (k..=MAX_LOG).any(|j| msgs.contains(ack(l, q, t, j))))
                        .fold(0, |acc, x| acc | bit(x)),
            )
        })
}

/// From `IsCommitted` (RaftCluster.tla:57).
pub(crate) fn is_committed(logs: TermIndexTermValueSet, msgs: MessageSet, t: i32, i: i32) -> bool {
    (i..=MAX_LOG).any(|k| replicated(logs, msgs, t, k))
}
