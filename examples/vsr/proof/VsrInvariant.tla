---------------------------- MODULE VsrInvariant ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The inductive invariant of VsrCluster. It speaks of two tables that the *)
(* specification does not keep: L[v] is the log of view v's primary, as    *)
(* long as it ever was in that view, and B[v] the length it had when the   *)
(* view started, or NoView if it never did. The invariant says that such   *)
(* tables exist.                                                           *)
(*                                                                         *)
(* Every operator takes the state as arguments: ns the replicas, nt the    *)
(* network and com the history committed. So a step of the cluster can be  *)
(* proved as a chain of smaller ones, whose states between are no states   *)
(* of the cluster.                                                         *)
(***************************************************************************)
EXTENDS VsrCluster

\* What the proofs assume of the constants: 2f + 1 replicas, and a view-number
\* that survives a crash.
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
Accepted(L, B, nt, q, n, v) ==
  \/ q = Primary(v) /\ Started(B, v) /\ n <= Len(L[v])
  \/ \E x \in n..MaxLog : Ok(q, v, x) \in nt

\* f + 1 replicas hold it, so it is committed; and no f + 1 ever will.
Chosen(L, B, nt, n, v) == \E Q \in Quorum : \A q \in Q : Accepted(L, B, nt, q, n, v)
Dead(L, B, ns, nt, n, v) ==
  \E Q \in Quorum : \A q \in Q : ns[q].view > v /\ ~ Accepted(L, B, nt, q, n, v)

\* Log l of view w has the first n operations of view v's log.
Covers(L, l, w, n, v) ==
  /\ v <= w /\ n <= Len(l) /\ n <= Len(L[v])
  /\ \A t \in 1..n : l[t] = L[v][t]

\* The commit-number k was reached in a view before u.
Below(L, B, nt, u, k) ==
  k = 0 \/ \E v \in View, n \in k..MaxLog : v < u /\ Chosen(L, B, nt, n, v)

\* Log l of view w has all that replica i accepted in a view before u and
\* that may be committed.
Brings(L, B, ns, nt, i, u, l, w) ==
  \A v \in View, n \in 1..MaxLog :
    (v < u /\ Accepted(L, B, nt, i, n, v))
      => Dead(L, B, ns, nt, n, v) \/ Covers(L, l, w, n, v)

-----------------------------------------------------------------------------
Types(ns, nt, com) ==
  /\ ns \in [Replica -> Node]
  /\ nt \subseteq Message
  /\ com \in BSeq(Commitment, MaxLog)

Tables(L, B) ==
  /\ L \in [View -> Log]
  /\ B \in [View -> OpNum \cup {NoView}]
  /\ \A v \in View : B[v] <= Len(L[v]) /\ (B[v] = NoView => L[v] = <<>>)

\* A view started while its primary was in it, and its primary starts it once.
StartsInv(B, ns) ==
  \A v \in View : Started(B, v) =>
    LET p == ns[Primary(v)]
    IN  p.view >= v /\ (p.view = v => p.status # "viewChange")

-----------------------------------------------------------------------------
(***************************************************************************)
(* A replica, by its status.                                               *)
(***************************************************************************)
NormalOk(L, B, nt, i, s) ==
  /\ s.lastNormal = s.view
  /\ Primary(s.view) = i =>
       /\ s.log = L[s.view]
       /\ \A j \in Replica, n \in 1..MaxLog :
            (j # i /\ n <= s.acked[j]) => Accepted(L, B, nt, j, n, s.view)

ChangeOk(L, B, nt, i, s) ==
  /\ s.lastNormal < s.view
  /\ s.dvcFrom = {} => s.dvcNormal = NoView /\ s.dvcCommit = 0
  /\ s.dvcFrom # {} =>
       /\ Primary(s.view) = i
       /\ InView(L, B, s.dvcLog, s.dvcNormal) /\ s.dvcNormal < s.view
       /\ Below(L, B, nt, s.view, s.dvcCommit)

\* The log l, commit-number k and view v of a primary, for replica i to take
\* over: they have all that i acknowledged in that view.
RestoresOk(L, B, nt, i, l, k, v) ==
  /\ InView(L, B, l, v) /\ k <= Len(l) /\ Below(L, B, nt, v + 1, k)
  /\ Primary(v) # i
  /\ \A n \in 1..MaxLog : Ok(i, v, n) \in nt => n <= Len(l)

RecoveringOk(L, B, nt, i, s) ==
  /\ s.log = <<>> /\ s.commit = 0
  /\ s.recCommit # NoCommit =>
       s.recView >= s.view /\ RestoresOk(L, B, nt, i, s.recLog, s.recCommit, s.recView)

ReplicaOk(L, B, nt, i, s) ==
  /\ s.me = i
  /\ s.status # "recovering" =>
       /\ InView(L, B, s.log, s.lastNormal)
       /\ s.commit <= Len(s.log) /\ Below(L, B, nt, s.lastNormal + 1, s.commit)
  /\ s.status = "normal" => NormalOk(L, B, nt, i, s)
  /\ s.status = "viewChange" => ChangeOk(L, B, nt, i, s)
  /\ s.status = "recovering" => RecoveringOk(L, B, nt, i, s)

ReplicasInv(L, B, ns, nt) == \A i \in Replica : ReplicaOk(L, B, nt, i, ns[i])

-----------------------------------------------------------------------------
(***************************************************************************)
(* A message, by its tag.                                                  *)
(***************************************************************************)
MessageOk(L, B, ns, nt, m) ==
  /\ m.tag = "Prepare" =>
       /\ Started(B, m.v) /\ m.n <= Len(L[m.v]) /\ L[m.v][m.n] = m.op
       /\ Below(L, B, nt, m.v + 1, m.k)
  /\ m.tag = "PrepareOk" =>
       /\ Started(B, m.v) /\ m.n <= Len(L[m.v]) /\ m.to = Primary(m.v)
       /\ ns[m.i].view >= m.v
       /\ ns[m.i].view = m.v => ns[m.i].status # "viewChange"
  /\ m.tag = "Commit" => Below(L, B, nt, m.v + 1, m.k)
  /\ m.tag = "DoViewChange" =>
       /\ InView(L, B, m.l, m.vn) /\ m.vn < m.v
       /\ Below(L, B, nt, m.v, m.k)
       /\ ns[m.i].view >= m.v
       /\ Brings(L, B, ns, nt, m.i, m.v, m.l, m.vn)
  /\ m.tag = "StartView" =>
       /\ InView(L, B, m.l, m.v) /\ m.k <= Len(m.l)
       /\ Below(L, B, nt, m.v + 1, m.k)
       /\ m.to # Primary(m.v)
  /\ m.tag = "Recovery" => m.x <= ns[m.i].nonce /\ m.to # m.i
  /\ m.tag = "RecoveryResponse" =>
       /\ m.x <= ns[m.to].nonce
       /\ m.k # NoCommit =>
            /\ InView(L, B, m.l, m.v) /\ m.k <= Len(m.l) /\ Below(L, B, nt, m.v + 1, m.k)
            /\ Primary(m.v) # m.to
            /\ (m.x = ns[m.to].nonce /\ ns[m.to].status = "recovering") =>
                 \A n \in 1..MaxLog : Ok(m.to, m.v, n) \in nt => n <= Len(m.l)

MessagesInv(L, B, ns, nt) == \A m \in nt : MessageOk(L, B, ns, nt, m)

-----------------------------------------------------------------------------
(***************************************************************************)
(* What becomes of what a replica accepted, as long as f + 1 replicas may  *)
(* still accept it: the replica still has it, unless it is recovering; a   *)
(* new primary has it from the DoViewChange messages it counted; and every *)
(* later view started with it.                                             *)
(***************************************************************************)
KeepsInv(L, B, ns, nt) ==
  \A i \in Replica : ns[i].status # "recovering" =>
    Brings(L, B, ns, nt, i, MaxView + 1, ns[i].log, ns[i].lastNormal)

GathersInv(L, B, ns, nt) ==
  \A p \in Replica : ns[p].status = "viewChange" =>
    \A i \in ns[p].dvcFrom :
      /\ ns[i].view >= ns[p].view
      /\ Brings(L, B, ns, nt, i, ns[p].view, ns[p].dvcLog, ns[p].dvcNormal)

CompleteInv(L, B, ns, nt) ==
  \A u \in View : Started(B, u) =>
    \A v \in View, n \in 1..MaxLog : v < u =>
      \/ Dead(L, B, ns, nt, n, v)
      \/ n <= B[u] /\ n <= Len(L[v]) /\ \A t \in 1..n : L[u][t] = L[v][t]

\* Each operation in the history was committed by the view it names.
CommittedInv(L, B, nt, com) ==
  \A t \in 1..Len(com) :
    \E v \in View, n \in t..MaxLog :
      v <= com[t].view /\ Chosen(L, B, nt, n, v) /\ L[v][t] = com[t].op

Holds(L, B, ns, nt, com) ==
  /\ Tables(L, B)
  /\ Types(ns, nt, com)
  /\ StartsInv(B, ns)
  /\ ReplicasInv(L, B, ns, nt)
  /\ MessagesInv(L, B, ns, nt)
  /\ KeepsInv(L, B, ns, nt)
  /\ GathersInv(L, B, ns, nt)
  /\ CompleteInv(L, B, ns, nt)
  /\ CommittedInv(L, B, nt, com)

\* The history has every operation that a replica knows to be committed.
VsrInv ==
  /\ \E L \in [View -> Log], B \in [View -> OpNum \cup {NoView}] :
       Holds(L, B, nodes, net, committed)
  /\ \A i \in Replica : nodes[i].commit <= Len(committed)
=============================================================================
