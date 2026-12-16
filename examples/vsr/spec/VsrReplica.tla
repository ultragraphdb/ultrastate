----------------------------- MODULE VsrReplica ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A replica of Viewstamped Replication (Viewstamped Replication           *)
(* Revisited, section 4: normal operation, view changes and recovery),     *)
(* written in TLA-core.                                                    *)
(*                                                                         *)
(* The replica is a value of type Node. Step(s, e) is its step: from state *)
(* s and event e, the next state and the messages it sends, at most       *)
(* N - 1. A received message is its own event; a local event (a client    *)
(* request, a timer, the primary's idle commit, the DoViewChange send, a   *)
(* crash) carries the choices the paper leaves free. An event whose action *)
(* is not enabled changes nothing.                                         *)
(*                                                                         *)
(* The op-number is Len(log). A crash keeps the replica's identity, its    *)
(* nonce counter, the clock the paper reads a nonce from, and, with        *)
(* DiskView, its view-number; it loses all else. ../paper/README.md lists  *)
(* every departure from the paper.                                         *)
(***************************************************************************)
EXTENDS Integers, FiniteSets, Sequences, BoundedSeq

CONSTANTS N,         \* the number of replicas, 2f + 1
          MaxView,   \* the largest view-number
          MaxLog,    \* the log's capacity
          MaxOp,     \* the largest operation
          MaxNonce,  \* the largest nonce: the number of recoveries of a replica
          FirstFaulty, LastFaulty, \* the replicas that may crash, in between
          DiskView,  \* TRUE: the view-number survives a crash;
                     \* FALSE: section 4.3 as published, which loses operations
          Buggy      \* TRUE: a recovering replica takes part in a view change

Replica == 0..(N - 1)
View == 0..MaxView
NoView == -1
OptView == View \cup {NoView}
Op == 0..MaxOp
Log == BSeq(Op, MaxLog)
OpNum == 0..MaxLog
NoCommit == -1
OptCommit == OpNum \cup {NoCommit}
Nonce == 1..MaxNonce
NoNonce == 0
OptNonce == Nonce \cup {NoNonce}
Status == {"normal", "viewChange", "recovering"}

Node == [me : Replica,
         \* kept across a crash: the clock a recovery reads its nonce from
         nonce : OptNonce,
         \* Figure 2, lost in a crash, the view but with DiskView; the
         \* op-number is Len(log)
         view : View, status : Status, log : Log, commit : OpNum,
         \* the latest view in which the status was normal (v' of DoViewChange)
         lastNormal : View,
         \* the primary: the greatest op-number each backup acknowledged
         acked : [Replica -> OpNum],
         \* a view change: the senders of StartViewChange for the view
         svcFrom : SUBSET Replica,
         \* the new primary: the senders of DoViewChange, and the log, v' and
         \* commit-number it takes from them
         dvcFrom : SUBSET Replica, dvcLog : Log, dvcNormal : OptView,
         dvcCommit : OpNum,
         \* a recovery: the senders of RecoveryResponse, the latest view among
         \* them, and the log and commit-number of that view's primary
         recFrom : SUBSET Replica, recView : OptView, recLog : Log,
         recCommit : OptCommit]

Message ==
       [tag : {"Prepare"}, to : Replica, v : View, op : Op, n : 1..MaxLog,
        k : OpNum]
  \cup [tag : {"PrepareOk"}, to : Replica, v : View, n : 1..MaxLog, i : Replica]
  \cup [tag : {"Commit"}, to : Replica, v : View, k : OpNum]
  \cup [tag : {"StartViewChange"}, to : Replica, v : View, i : Replica]
  \cup [tag : {"DoViewChange"}, to : Replica, v : View, l : Log, vn : View,
        k : OpNum, i : Replica]
  \cup [tag : {"StartView"}, to : Replica, v : View, l : Log, k : OpNum]
  \cup [tag : {"Recovery"}, to : Replica, i : Replica, x : Nonce]
  \cup [tag : {"RecoveryResponse"}, to : Replica, v : View, x : Nonce, l : Log,
        k : OptCommit, j : Replica]

LocalEvent ==
       [tag : {"ClientRequest"}, op : Op]
  \cup [tag : {"Timeout", "SendCommit", "SendDoViewChange", "Crash"}]

Event == LocalEvent \cup Message

NodeOut == [node : Node, out : BSeq(Message, N - 1)]

NoAcks == [j \in Replica |-> 0]

InitNode(i) ==
  [me |-> i, nonce |-> NoNonce,
   view |-> 0, status |-> "normal", log |-> <<>>, commit |-> 0, lastNormal |-> 0,
   acked |-> NoAcks, svcFrom |-> {},
   dvcFrom |-> {}, dvcLog |-> <<>>, dvcNormal |-> NoView, dvcCommit |-> 0,
   recFrom |-> {}, recView |-> NoView, recLog |-> <<>>, recCommit |-> NoCommit]

\* The threshold f of a group of 2f + 1.
F == (N - 1) \div 2

\* The primary of view v, chosen round-robin (section 4).
Primary(v) == v % N

IsPrimary(s) == Primary(s.view) = s.me

\* The t-th replica after me, for t in 1..N-1: the others, in turn.
Peer(me, t) == (me + t) % N

\* Whether the replica takes part in a view change: only when it is not
\* recovering (section 4.3). Buggy lets a recovering replica take part.
Active(s) == s.status # "recovering" \/ Buggy

Max(a, b) == IF a >= b THEN a ELSE b
Min(a, b) == IF a <= b THEN a ELSE b

\* Whether f backups other than me acknowledged op-number n of a log of
\* length len.
Acked(me, a, len, n) ==
  n <= len /\ Cardinality({j \in Replica : j # me /\ a[j] >= n}) >= F

\* The greatest op-number of a log of length len that f backups acknowledged.
CommitPoint(me, a, len) ==
  CHOOSE n \in OpNum :
    Acked(me, a, len, n) /\ \A x \in (n + 1)..MaxLog : ~ Acked(me, a, len, x)

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

\* The view change's and the recovery's scratch fields back to their
\* initial values.
Settled(s) ==
  [s EXCEPT !.acked = NoAcks, !.svcFrom = {},
            !.dvcFrom = {}, !.dvcLog = <<>>, !.dvcNormal = NoView, !.dvcCommit = 0,
            !.recFrom = {}, !.recView = NoView, !.recLog = <<>>,
            !.recCommit = NoCommit]

SVCs(me, v) ==
  [t \in 1..(N - 1) |->
     [tag |-> "StartViewChange", to |-> Peer(me, t), v |-> v, i |-> me]]

\* Section 4.2, step 1: status view-change in view v, and StartViewChange to
\* the others; from holds the replicas known to have asked for view v.
Join(s, v, from) ==
  [node |-> [Settled(s) EXCEPT !.view = v, !.status = "viewChange",
                               !.svcFrom = from],
   out |-> SVCs(s.me, v)]

DVC(s) ==
  [tag |-> "DoViewChange", to |-> Primary(s.view), v |-> s.view, l |-> s.log,
   vn |-> s.lastNormal, k |-> s.commit, i |-> s.me]

StartViews(me, v, l, k) ==
  [t \in 1..(N - 1) |->
     [tag |-> "StartView", to |-> Peer(me, t), v |-> v, l |-> l, k |-> k]]

Step(s, e) ==
  CASE e.tag = "ClientRequest" ->
         IF s.status = "normal" /\ IsPrimary(s) /\ Len(s.log) < MaxLog
         THEN [node |-> [s EXCEPT !.log = Append(@, e.op)],
               out |-> [t \in 1..(N - 1) |->
                          [tag |-> "Prepare", to |-> Peer(s.me, t), v |-> s.view,
                           op |-> e.op, n |-> Len(s.log) + 1, k |-> s.commit]]]
         ELSE Quiet(s)
    [] e.tag = "Prepare" ->
         IF /\ s.status = "normal" /\ e.v = s.view /\ ~ IsPrimary(s)
            /\ e.n = Len(s.log) + 1
         THEN Send([s EXCEPT !.log = Append(@, e.op),
                             !.commit = Max(@, Min(e.k, e.n))],
                   [tag |-> "PrepareOk", to |-> Primary(s.view), v |-> s.view,
                    n |-> e.n, i |-> s.me])
         ELSE Quiet(s)
    [] e.tag = "PrepareOk" ->
         IF /\ s.status = "normal" /\ e.v = s.view /\ IsPrimary(s)
            /\ e.n <= Len(s.log)
         THEN LET a == [s.acked EXCEPT ![e.i] = Max(@, e.n)]
              IN  Quiet([s EXCEPT !.acked = a,
                           !.commit = Max(@, CommitPoint(s.me, a, Len(s.log)))])
         ELSE Quiet(s)
    [] e.tag = "SendCommit" ->
         IF s.status = "normal" /\ IsPrimary(s) /\ s.commit = Len(s.log)
         THEN [node |-> s,
               out |-> [t \in 1..(N - 1) |->
                          [tag |-> "Commit", to |-> Peer(s.me, t), v |-> s.view,
                           k |-> s.commit]]]
         ELSE Quiet(s)
    [] e.tag = "Commit" ->
         IF s.status = "normal" /\ e.v = s.view /\ ~ IsPrimary(s)
         THEN Quiet([s EXCEPT !.commit = Max(@, Min(e.k, Len(s.log)))])
         ELSE Quiet(s)
    [] e.tag = "Timeout" ->
         IF /\ Active(s)
            /\ s.view < MaxView
            /\ (s.status = "viewChange" \/ ~ IsPrimary(s))
         THEN Join(s, s.view + 1, {})
         ELSE Quiet(s)
    [] e.tag = "StartViewChange" ->
         IF ~ Active(s) \/ e.v < s.view THEN Quiet(s)
         ELSE IF e.v > s.view THEN Join(s, e.v, {e.i})
         ELSE IF s.status = "viewChange"
         THEN Quiet([s EXCEPT !.svcFrom = @ \cup {e.i}])
         ELSE Quiet(s)
    \* Section 4.2, step 2.
    [] e.tag = "SendDoViewChange" ->
         IF s.status = "viewChange" /\ Cardinality(s.svcFrom) >= F
         THEN Send(s, DVC(s))
         ELSE Quiet(s)
    [] e.tag = "DoViewChange" ->
         IF \/ ~ Active(s) \/ Primary(e.v) # s.me \/ e.v < s.view
            \/ e.v = s.view /\ (s.status # "viewChange" \/ e.i \in s.dvcFrom)
         THEN Quiet(s)
         \* The first DoViewChange of a later view starts the view change.
         ELSE IF e.v > s.view
         THEN [node |-> [Settled(s) EXCEPT !.view = e.v, !.status = "viewChange",
                                           !.dvcFrom = {e.i}, !.dvcLog = e.l,
                                           !.dvcNormal = e.vn, !.dvcCommit = e.k],
               out |-> SVCs(s.me, e.v)]
         \* Section 4.2, step 3: the log with the greatest v', among those the
         \* greatest op-number, and the greatest commit-number.
         ELSE LET from == s.dvcFrom \cup {e.i}
                  newer == \/ e.vn > s.dvcNormal
                           \/ e.vn = s.dvcNormal /\ Len(e.l) > Len(s.dvcLog)
                  l == IF newer THEN e.l ELSE s.dvcLog
                  vn == IF newer THEN e.vn ELSE s.dvcNormal
                  k == Max(s.dvcCommit, e.k)
              IN  IF Cardinality(from) >= F + 1 /\ s.me \in from
                  THEN [node |-> [Settled(s) EXCEPT !.status = "normal", !.log = l,
                                                    !.commit = k,
                                                    !.lastNormal = s.view],
                        out |-> StartViews(s.me, s.view, l, k)]
                  ELSE Quiet([s EXCEPT !.dvcFrom = from, !.dvcLog = l,
                                       !.dvcNormal = vn, !.dvcCommit = k])
    [] e.tag = "StartView" ->
         IF Active(s) /\ (e.v > s.view \/ (e.v = s.view /\ s.status = "viewChange"))
         THEN LET k == Max(s.commit, e.k)
                  b == [Settled(s) EXCEPT !.view = e.v, !.status = "normal",
                                          !.log = e.l, !.commit = k,
                                          !.lastNormal = e.v]
              IN  IF Len(e.l) > k
                  THEN Send(b, [tag |-> "PrepareOk", to |-> Primary(e.v),
                                v |-> e.v, n |-> Len(e.l), i |-> s.me])
                  ELSE Quiet(b)
         ELSE Quiet(s)
    [] e.tag = "Crash" ->
         IF s.nonce < MaxNonce /\ FirstFaulty <= s.me /\ s.me <= LastFaulty
         THEN [node |-> [Settled(s) EXCEPT !.nonce = @ + 1,
                                           !.view = IF DiskView THEN @ ELSE 0,
                                           !.status = "recovering", !.log = <<>>,
                                           !.commit = 0, !.lastNormal = 0],
               out |-> [t \in 1..(N - 1) |->
                          [tag |-> "Recovery", to |-> Peer(s.me, t), i |-> s.me,
                           x |-> s.nonce + 1]]]
         ELSE Quiet(s)
    [] e.tag = "Recovery" ->
         IF s.status = "normal"
         THEN Send(s, [tag |-> "RecoveryResponse", to |-> e.i, v |-> s.view,
                       x |-> e.x,
                       l |-> IF IsPrimary(s) THEN s.log ELSE <<>>,
                       k |-> IF IsPrimary(s) THEN s.commit ELSE NoCommit,
                       j |-> s.me])
         ELSE Quiet(s)
    [] e.tag = "RecoveryResponse" ->
         \* A response from a view before the replica's own does not count.
         IF s.status = "recovering" /\ e.x = s.nonce /\ e.v >= s.view
         \* Section 4.3, step 3: the latest view among the responses, and the
         \* log and commit-number of that view's primary once its response,
         \* the one whose k is not NoCommit, arrives.
         THEN LET from == s.recFrom \cup {e.j}
                  later == e.v > s.recView
                  fromPrimary == e.v >= s.recView /\ e.k # NoCommit
                  w == IF later THEN e.v ELSE s.recView
                  l == IF fromPrimary THEN e.l ELSE IF later THEN <<>> ELSE s.recLog
                  k == IF fromPrimary THEN e.k
                       ELSE IF later THEN NoCommit ELSE s.recCommit
              IN  IF Cardinality(from) >= F + 1 /\ w # NoView /\ k # NoCommit
                  THEN Quiet([Settled(s) EXCEPT !.status = "normal", !.view = w,
                                                !.log = l, !.commit = k,
                                                !.lastNormal = w])
                  ELSE Quiet([s EXCEPT !.recFrom = from, !.recView = w,
                                       !.recLog = l, !.recCommit = k])
         ELSE Quiet(s)
=============================================================================
