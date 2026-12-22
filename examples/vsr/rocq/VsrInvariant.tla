---------------------------- MODULE VsrInvariant ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The inductive invariant of VsrCluster. It speaks of two tables that the *)
(* specification does not keep: L[v] is the log of view v's primary, as    *)
(* long as it ever was in that view, and B[v] the length it had when the   *)
(* view started, or NoView if it never did. The invariant says that such   *)
(* tables exist. The Rocq text of its lemmas is generated from it, for     *)
(* every odd number of replicas and every bound on views, logs, operations *)
(* and nonces.                                                             *)
(***************************************************************************)
EXTENDS VsrCluster

\* 2f + 1 replicas, and a view-number that survives a crash.
ASSUME Constants == /\ N \in Nat
                    /\ N % 2 = 1
                    /\ MaxView \in Nat
                    /\ MaxLog \in Nat
                    /\ MaxOp \in Nat
                    /\ MaxNonce \in Nat
                    /\ DiskView = TRUE
                    /\ Buggy = FALSE

Quorum == {Q \in SUBSET Replica : Cardinality(Q) >= F + 1}

\* Replica i acknowledged its log up to op-number n in view v.
Ok(i, v, n) == [tag |-> "PrepareOk", to |-> Primary(v), v |-> v, n |-> n, i |-> i]

Started(B, v) == v \in View /\ B[v] # NoView

\* Log l is one that a replica may hold in view v: a beginning of the view's
\* log, with all that the view started with.
InView(L, B, l, v) ==
  /\ Started(B, v)
  /\ B[v] <= Len(l) /\ Len(l) <= Len(L[v])
  /\ \A t \in 1..Len(l) : l[t] = L[v][t]

\* Replica q holds view v's log up to op-number n, or did: it is the view's
\* primary, or acknowledged n in it.
Accepted(L, B, q, n, v) ==
  \/ q = Primary(v) /\ Started(B, v) /\ n <= Len(L[v])
  \/ \E x \in n..MaxLog : Ok(q, v, x) \in net

\* f + 1 replicas hold it, so it is committed; and no f + 1 ever will.
Chosen(L, B, n, v) == \E Q \in Quorum : \A q \in Q : Accepted(L, B, q, n, v)
Dead(L, B, n, v) ==
  \E Q \in Quorum : \A q \in Q : nodes[q].view > v /\ ~ Accepted(L, B, q, n, v)

\* Log l of view w has the first n operations of view v's log.
Covers(L, l, w, n, v) ==
  /\ v <= w /\ n <= Len(l) /\ n <= Len(L[v])
  /\ \A t \in 1..n : l[t] = L[v][t]

\* The commit-number k was reached in a view before u.
Below(L, B, u, k) ==
  k = 0 \/ \E v \in View, n \in k..MaxLog : v < u /\ Chosen(L, B, n, v)

\* Log l of view w has all that replica i accepted in a view before u and
\* that may be committed.
Brings(L, B, i, u, l, w) ==
  \A v \in View, n \in 1..MaxLog :
    (v < u /\ Accepted(L, B, i, n, v)) => Dead(L, B, n, v) \/ Covers(L, l, w, n, v)

-----------------------------------------------------------------------------
Tables(L, B) == \A v \in View : B[v] <= Len(L[v]) /\ (B[v] = NoView => L[v] = <<>>)

\* A view started while its primary was in it, and its primary starts it once.
StartsInv(B) ==
  \A v \in View : Started(B, v) =>
    /\ nodes[Primary(v)].view >= v
    /\ nodes[Primary(v)].view = v => nodes[Primary(v)].status # "viewChange"

-----------------------------------------------------------------------------
(***************************************************************************)
(* A replica, by its status.                                               *)
(***************************************************************************)
NormalOk(L, B, i, s) ==
  /\ s.lastNormal = s.view
  /\ Primary(s.view) = i =>
       /\ s.log = L[s.view]
       /\ \A j \in Replica, n \in 1..MaxLog :
            (j # i /\ n <= s.acked[j]) => Accepted(L, B, j, n, s.view)

ChangeOk(L, B, i, s) ==
  /\ s.lastNormal < s.view
  /\ s.dvcFrom = {} => s.dvcNormal = NoView /\ s.dvcCommit = 0
  /\ s.dvcFrom # {} =>
       /\ Primary(s.view) = i
       /\ InView(L, B, s.dvcLog, s.dvcNormal) /\ s.dvcNormal < s.view
       /\ Below(L, B, s.view, s.dvcCommit)

\* The log l, commit-number k and view v of a primary, for replica i to take
\* over: they have all that i acknowledged in that view.
RestoresOk(L, B, i, l, k, v) ==
  /\ InView(L, B, l, v) /\ k <= Len(l) /\ Below(L, B, v + 1, k)
  /\ Primary(v) # i
  /\ \A n \in 1..MaxLog : Ok(i, v, n) \in net => n <= Len(l)

RecoveringOk(L, B, i, s) ==
  /\ s.log = <<>> /\ s.commit = 0
  /\ s.recCommit # NoCommit =>
       s.recView >= s.view /\ RestoresOk(L, B, i, s.recLog, s.recCommit, s.recView)

ReplicaOk(L, B, i, s) ==
  /\ s.me = i
  /\ s.status # "recovering" =>
       /\ InView(L, B, s.log, s.lastNormal)
       /\ s.commit <= Len(s.log) /\ Below(L, B, s.lastNormal + 1, s.commit)
  /\ s.status = "normal" => NormalOk(L, B, i, s)
  /\ s.status = "viewChange" => ChangeOk(L, B, i, s)
  /\ s.status = "recovering" => RecoveringOk(L, B, i, s)

ReplicasInv(L, B) == \A i \in Replica : ReplicaOk(L, B, i, nodes[i])

-----------------------------------------------------------------------------
(***************************************************************************)
(* The messages, by their tags.                                            *)
(***************************************************************************)
NormalMessagesInv(L, B) ==
  /\ \A m \in net : m.tag = "Prepare" =>
       /\ Started(B, m.v) /\ m.n <= Len(L[m.v]) /\ L[m.v][m.n] = m.op
       /\ Below(L, B, m.v + 1, m.k)
  /\ \A m \in net : m.tag = "PrepareOk" =>
       /\ Started(B, m.v) /\ m.n <= Len(L[m.v]) /\ m.to = Primary(m.v)
       /\ nodes[m.i].view >= m.v
       /\ nodes[m.i].view = m.v => nodes[m.i].status # "viewChange"
  /\ \A m \in net : m.tag = "Commit" => Below(L, B, m.v + 1, m.k)

ChangeMessagesInv(L, B) ==
  /\ \A m \in net : m.tag = "DoViewChange" =>
       /\ InView(L, B, m.l, m.vn) /\ m.vn < m.v
       /\ Below(L, B, m.v, m.k)
       /\ nodes[m.i].view >= m.v
       /\ Brings(L, B, m.i, m.v, m.l, m.vn)
  /\ \A m \in net : m.tag = "StartView" =>
       /\ InView(L, B, m.l, m.v) /\ m.k <= Len(m.l)
       /\ Below(L, B, m.v + 1, m.k)
       /\ m.to # Primary(m.v)

RecoveryMessagesInv(L, B) ==
  /\ \A m \in net : m.tag = "Recovery" => m.x <= nodes[m.i].nonce /\ m.to # m.i
  /\ \A m \in net : m.tag = "RecoveryResponse" =>
       /\ m.x <= nodes[m.to].nonce
       /\ m.k # NoCommit =>
            /\ InView(L, B, m.l, m.v) /\ m.k <= Len(m.l) /\ Below(L, B, m.v + 1, m.k)
            /\ Primary(m.v) # m.to
            /\ (m.x = nodes[m.to].nonce /\ nodes[m.to].status = "recovering") =>
                 \A n \in 1..MaxLog : Ok(m.to, m.v, n) \in net => n <= Len(m.l)

-----------------------------------------------------------------------------
(***************************************************************************)
(* What becomes of what a replica accepted, as long as f + 1 replicas may  *)
(* still accept it: the replica still has it, unless it is recovering; a   *)
(* new primary has it from the DoViewChange messages it counted; and every *)
(* later view started with it.                                             *)
(***************************************************************************)
KeepsInv(L, B) ==
  \A i \in Replica : nodes[i].status # "recovering" =>
    Brings(L, B, i, MaxView + 1, nodes[i].log, nodes[i].lastNormal)

GathersInv(L, B) ==
  \A p \in Replica : nodes[p].status = "viewChange" =>
    \A i \in nodes[p].dvcFrom :
      /\ nodes[i].view >= nodes[p].view
      /\ Brings(L, B, i, nodes[p].view, nodes[p].dvcLog, nodes[p].dvcNormal)

CompleteInv(L, B) ==
  \A u \in View : Started(B, u) =>
    \A v \in View, n \in 1..MaxLog : v < u =>
      \/ Dead(L, B, n, v)
      \/ n <= B[u] /\ n <= Len(L[v]) /\ \A t \in 1..n : L[u][t] = L[v][t]

\* Each operation in the history was committed by the view it names.
CommittedInv(L, B) ==
  \A t \in 1..Len(committed) :
    \E v \in View, n \in t..MaxLog :
      v <= committed[t].view /\ Chosen(L, B, n, v) /\ L[v][t] = committed[t].op

TablesInv ==
  \E L \in [View -> Log], B \in [View -> OpNum \cup {NoView}] :
    /\ Tables(L, B)
    /\ StartsInv(B)
    /\ ReplicasInv(L, B)
    /\ NormalMessagesInv(L, B)
    /\ ChangeMessagesInv(L, B)
    /\ RecoveryMessagesInv(L, B)
    /\ KeepsInv(L, B)
    /\ GathersInv(L, B)
    /\ CompleteInv(L, B)
    /\ CommittedInv(L, B)

\* The history has every operation that a replica knows to be committed.
HistoryInv == \A i \in Replica : nodes[i].commit <= Len(committed)

VsrInv == /\ TypeOK
          /\ HistoryInv
          /\ TablesInv
=============================================================================
