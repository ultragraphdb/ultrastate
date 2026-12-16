// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 a4c66076151619397bf2ae160564f1d338e6e71c5aa284063cbad5fa1341c24c

//! The operators of VsrReplica.tla that `step` and `init_node` call.

use crate::{
    at, bit, card, narrow, witness, Commitment, CommitmentSeq1, Int, IntSeq1, Message, MessageCase,
    MessageSeq2, Node, NodeOut, Set, Status, F, N, NO_COMMIT, NO_NONCE, NO_VIEW, OP_NUM, REPLICA,
};

/// From `Primary` (VsrReplica.tla:103).
pub(crate) fn primary(v: i32) -> i32 {
    v.rem_euclid(N)
}

/// From `IsPrimary` (VsrReplica.tla:105).
pub(crate) fn is_primary(s: Node) -> bool {
    primary(i32::from(s.view)) == i32::from(s.me)
}

/// From `Peer` (VsrReplica.tla:108).
pub(crate) fn peer(me: i32, t: i32) -> i32 {
    (me + t).rem_euclid(N)
}

/// From `Quiet` (VsrReplica.tla:127).
pub(crate) fn quiet(s: Node) -> NodeOut {
    NodeOut {
        node: s,
        out: MessageSeq2::EMPTY,
    }
}

/// From `Min` (VsrReplica.tla:115).
pub(crate) fn min(a: i32, b: i32) -> i32 {
    if a <= b {
        a
    } else {
        b
    }
}

/// From `Max` (VsrReplica.tla:114).
pub(crate) fn max(a: i32, b: i32) -> i32 {
    if a >= b {
        a
    } else {
        b
    }
}

/// From `Send` (VsrReplica.tla:128).
pub(crate) fn send(s: Node, m: Message) -> NodeOut {
    NodeOut {
        node: s,
        out: MessageSeq2::EMPTY.push(m),
    }
}

/// From `Acked` (VsrReplica.tla:119).
pub(crate) fn acked(me: i32, a: [Int; 3], len: i32, n: i32) -> bool {
    (n <= len)
        && (card(
            REPLICA
                .iter()
                .copied()
                .filter(|&j| (j != me) && (i32::from(at(&a, j)) >= n))
                .fold(0, |acc, x| acc | bit(x)),
        ) >= F)
}

/// From `CommitPoint` (VsrReplica.tla:123).
pub(crate) fn commit_point(me: i32, a: [Int; 3], len: i32) -> i32 {
    witness(OP_NUM.iter().copied().rev().find(|&n| acked(me, a, len, n)))
}

/// From `Active` (VsrReplica.tla:112).
pub(crate) fn active(s: Node) -> bool {
    s.status != Status::Recovering
}

/// From `NoAcks` (VsrReplica.tla:90).
pub(crate) fn no_acks() -> [Int; 3] {
    REPLICA.map(|_| narrow(0))
}

/// From `Settled` (VsrReplica.tla:132).
pub(crate) fn settled(s: Node) -> Node {
    let mut r = s;
    r.acked = no_acks();
    r.svc_from = 0;
    r.dvc_from = 0;
    r.dvc_log = IntSeq1::EMPTY;
    r.dvc_normal = narrow(NO_VIEW);
    r.dvc_commit = narrow(0);
    r.rec_from = 0;
    r.rec_view = narrow(NO_VIEW);
    r.rec_log = IntSeq1::EMPTY;
    r.rec_commit = narrow(NO_COMMIT);
    r
}

/// From `SVCs` (VsrReplica.tla:138), as `MessageSeq2`.
pub(crate) fn s_v_cs_message_seq2(me: i32, v: i32) -> MessageSeq2 {
    MessageSeq2::from_fn(N - 1, |t| {
        Message(MessageCase::StartViewChange {
            to: narrow(peer(me, t)),
            v: narrow(v),
            i: narrow(me),
        })
    })
}

/// From `Join` (VsrReplica.tla:144).
pub(crate) fn join(s: Node, v: i32, from: Set) -> NodeOut {
    NodeOut {
        node: {
            let mut r = settled(s);
            r.view = narrow(v);
            r.status = Status::ViewChange;
            r.svc_from = from;
            r
        },
        out: s_v_cs_message_seq2(i32::from(s.me), v),
    }
}

/// From `DVC` (VsrReplica.tla:149).
pub(crate) fn d_v_c(s: Node) -> Message {
    Message(MessageCase::DoViewChange {
        to: narrow(primary(i32::from(s.view))),
        v: s.view,
        l: s.log,
        vn: s.last_normal,
        k: s.commit,
        i: s.me,
    })
}

/// From `StartViews` (VsrReplica.tla:153), as `MessageSeq2`.
pub(crate) fn start_views_message_seq2(me: i32, v: i32, l: IntSeq1, k: i32) -> MessageSeq2 {
    MessageSeq2::from_fn(N - 1, |t| {
        Message(MessageCase::StartView {
            to: narrow(peer(me, t)),
            v: narrow(v),
            l,
            k: narrow(k),
        })
    })
}

/// From `InitNode` (VsrReplica.tla:92).
#[must_use]
pub fn init_node(i: i32) -> Node {
    Node {
        me: narrow(i),
        nonce: narrow(NO_NONCE),
        view: narrow(0),
        status: Status::Normal,
        log: IntSeq1::EMPTY,
        commit: narrow(0),
        last_normal: narrow(0),
        acked: no_acks(),
        svc_from: 0,
        dvc_from: 0,
        dvc_log: IntSeq1::EMPTY,
        dvc_normal: narrow(NO_VIEW),
        dvc_commit: narrow(0),
        rec_from: 0,
        rec_view: narrow(NO_VIEW),
        rec_log: IntSeq1::EMPTY,
        rec_commit: narrow(NO_COMMIT),
    }
}

/// From `NewlyCommitted` (VsrCluster.tla:35), as `CommitmentSeq1`.
pub(crate) fn newly_committed_commitment_seq1(s: Node, hist: CommitmentSeq1) -> CommitmentSeq1 {
    let c = min(i32::from(s.commit), s.log.len());
    let h = hist.len();
    CommitmentSeq1::from_fn(if c > h { c - h } else { 0 }, |t| Commitment {
        op: narrow(s.log.item(h + t)),
        view: s.view,
    })
}
