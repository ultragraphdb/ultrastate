------------------------------ MODULE VsrViews ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Two quorums of replicas meet; what a later view has of an earlier one's *)
(* log; and what stays true while views rise and logs, starts of views and *)
(* messages are added.                                                     *)
(***************************************************************************)
EXTENDS VsrInvariant, FiniteSetTheorems, TLAPS

LEMMA Group == F \in Nat /\ N = 2 * F + 1 /\ N >= 1
BY Constants DEF F

LEMMA ReplicaFinite == IsFiniteSet(Replica) /\ Cardinality(Replica) = N
BY Group, FS_Interval DEF Replica

LEMMA CardinalityOfReplicas ==
  ASSUME NEW Q \in SUBSET Replica
  PROVE  Cardinality(Q) \in Nat /\ IsFiniteSet(Q)
BY ReplicaFinite, FS_Subset, FS_CardinalityType

LEMMA QuorumsMeet ==
  ASSUME NEW Q \in Quorum, NEW R \in Quorum
  PROVE  \E a \in Replica : a \in Q /\ a \in R
<1>1. /\ Q \subseteq Replica /\ R \subseteq Replica
      /\ Cardinality(Q) >= F + 1 /\ Cardinality(R) >= F + 1
  BY DEF Quorum
<1>2. Cardinality(Q) + Cardinality(R) > Cardinality(Replica)
  BY <1>1, CardinalityOfReplicas, ReplicaFinite, Group
<1>3. Q \cap R # {}
  BY <1>1, <1>2, ReplicaFinite, FS_MajoritiesIntersect
<1>. QED  BY <1>1, <1>3

LEMMA PrimaryType == \A v \in View : Primary(v) \in Replica
BY Constants, Group DEF View, Primary, Replica

LEMMA PeerType ==
  ASSUME NEW i \in Replica, NEW t \in 1..(N - 1)
  PROVE  Peer(i, t) \in Replica /\ Peer(i, t) # i
<1>1. /\ i \in Nat /\ t \in Nat /\ i < N /\ t >= 1 /\ t < N /\ N \in Nat /\ N >= 1
      /\ i + t \in Nat /\ i + t < 2 * N
  BY Group DEF Replica
<1>2. CASE i + t < N
  <2>1. (i + t) % N = i + t
    BY <1>1, <1>2
  <2>. QED  BY <1>1, <1>2, <2>1 DEF Peer, Replica
<1>3. CASE i + t >= N
  <2>1. (i + t) % N = i + t - N
    BY <1>1, <1>3
  <2>. QED  BY <1>1, <1>3, <2>1 DEF Peer, Replica
<1>. QED  BY <1>1, <1>2, <1>3

-----------------------------------------------------------------------------
LEMMA BSeqIs ==
  ASSUME NEW T, NEW n \in Nat, NEW a
  PROVE  a \in BSeq(T, n) <=> a \in Seq(T) /\ Len(a) <= n
BY DEF BSeq

LEMMA Numbers ==
  /\ \A v \in View : v \in Nat /\ v <= MaxView /\ v # NoView
  /\ \A v \in OptView : v \in Int /\ (v # NoView => v \in View)
  /\ \A n \in OpNum : n \in Nat /\ n <= MaxLog /\ n # NoCommit
  /\ \A n \in OptCommit : n # NoCommit => n \in OpNum
  /\ \A x \in OptNonce : x \in Nat
  /\ \A n \in 1..MaxLog : n \in Nat /\ n >= 1 /\ n \in OpNum
  /\ 0 \in OpNum /\ 0 \in View /\ NoView \notin View /\ NoCommit \notin OpNum
BY Constants DEF View, OptView, NoView, OpNum, OptCommit, NoCommit, OptNonce, Nonce, NoNonce

LEMMA LogIs ==
  \A l : l \in Log <=> l \in Seq(Op) /\ Len(l) <= MaxLog
BY BSeqIs, Constants DEF Log

LEMMA LogTypes ==
  ASSUME NEW l \in Log
  PROVE  /\ l \in Seq(Op) /\ Len(l) \in Nat /\ Len(l) \in OpNum
         /\ \A t \in 1..Len(l) : l[t] \in Op
BY LogIs, Constants DEF OpNum

LEMMA NodeTypes ==
  ASSUME NEW s \in Node
  PROVE  /\ s.me \in Replica /\ s.nonce \in OptNonce /\ s.view \in View /\ s.status \in Status
         /\ s.log \in Log /\ s.commit \in OpNum /\ s.lastNormal \in View
         /\ s.acked \in [Replica -> OpNum] /\ s.svcFrom \in SUBSET Replica
         /\ s.dvcFrom \in SUBSET Replica /\ s.dvcLog \in Log /\ s.dvcNormal \in OptView
         /\ s.dvcCommit \in OpNum /\ s.recFrom \in SUBSET Replica /\ s.recView \in OptView
         /\ s.recLog \in Log /\ s.recCommit \in OptCommit
BY DEF Node

LEMMA MessageTypes ==
  ASSUME NEW m \in Message
  PROVE  /\ m.to \in Replica
         /\ m.tag \in {"Prepare", "PrepareOk", "Commit", "StartViewChange", "DoViewChange",
                       "StartView", "Recovery", "RecoveryResponse"}
         /\ m.tag = "Prepare" => m.v \in View /\ m.op \in Op /\ m.n \in 1..MaxLog /\ m.k \in OpNum
         /\ m.tag = "PrepareOk" => m.v \in View /\ m.n \in 1..MaxLog /\ m.i \in Replica
         /\ m.tag = "Commit" => m.v \in View /\ m.k \in OpNum
         /\ m.tag = "StartViewChange" => m.v \in View /\ m.i \in Replica
         /\ m.tag = "DoViewChange" =>
              m.v \in View /\ m.l \in Log /\ m.vn \in View /\ m.k \in OpNum /\ m.i \in Replica
         /\ m.tag = "StartView" => m.v \in View /\ m.l \in Log /\ m.k \in OpNum
         /\ m.tag = "Recovery" => m.i \in Replica /\ m.x \in Nonce
         /\ m.tag = "RecoveryResponse" =>
              /\ m.v \in View /\ m.x \in Nonce /\ m.l \in Log /\ m.k \in OptCommit
              /\ m.j \in Replica
BY DEF Message

LEMMA TableTypes ==
  ASSUME NEW L, NEW B, Tables(L, B), NEW v \in View
  PROVE  /\ L[v] \in Log /\ L[v] \in Seq(Op) /\ Len(L[v]) \in Nat /\ Len(L[v]) <= MaxLog
         /\ B[v] \in Int /\ (B[v] # NoView => B[v] \in OpNum /\ B[v] \in Nat)
         /\ B[v] <= Len(L[v])
BY LogTypes, LogIs, Numbers DEF Tables, NoView

-----------------------------------------------------------------------------
(***************************************************************************)
(* Views and logs.                                                         *)
(***************************************************************************)
LEMMA AcceptedInLog ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, Tables(L, B), MessagesInv(L, B, ns, nt),
         NEW q \in Replica, NEW v \in View, NEW n \in 1..MaxLog, Accepted(L, B, nt, q, n, v)
  PROVE  Started(B, v) /\ n <= Len(L[v])
<1>1. CASE q = Primary(v) /\ Started(B, v) /\ n <= Len(L[v])
  BY <1>1
<1>2. ASSUME NEW x \in n..MaxLog, Ok(q, v, x) \in nt PROVE Started(B, v) /\ n <= Len(L[v])
  <2>1. MessageOk(L, B, ns, nt, Ok(q, v, x))
    BY <1>2 DEF MessagesInv
  <2>2. Started(B, v) /\ x <= Len(L[v])
    BY <2>1 DEF MessageOk, Ok
  <2>. QED  BY <2>2, TableTypes, Constants
<1>. QED  BY <1>1, <1>2 DEF Accepted

\* A quorum is not empty.
LEMMA ChosenInLog ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, Tables(L, B), MessagesInv(L, B, ns, nt),
         NEW v \in View, NEW n \in 1..MaxLog, Chosen(L, B, nt, n, v)
  PROVE  Started(B, v) /\ n <= Len(L[v])
<1>1. PICK Q \in Quorum : \A q \in Q : Accepted(L, B, nt, q, n, v)
  BY DEF Chosen
<1>2. PICK q \in Replica : q \in Q
  BY QuorumsMeet
<1>. QED  BY <1>1, <1>2, AcceptedInLog

\* What a quorum accepted is not dead, so every later view started with it.
LEMMA ChosenStarts ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, CompleteInv(L, B, ns, nt),
         NEW v \in View, NEW n \in 1..MaxLog, Chosen(L, B, nt, n, v),
         NEW u \in View, v < u, Started(B, u)
  PROVE  n <= B[u] /\ \A t \in 1..n : L[u][t] = L[v][t]
<1>1. ~ Dead(L, B, ns, nt, n, v)
  BY QuorumsMeet DEF Chosen, Dead
<1>. QED  BY <1>1 DEF CompleteInv

\* Two logs of views with committed beginnings agree on the shorter one.
LEMMA ChosenAgree ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, Tables(L, B), MessagesInv(L, B, ns, nt),
         CompleteInv(L, B, ns, nt),
         NEW v \in View, NEW n \in 1..MaxLog, Chosen(L, B, nt, n, v),
         NEW w \in View, NEW m \in 1..MaxLog, Chosen(L, B, nt, m, w),
         NEW t \in Nat, t >= 1, t <= n, t <= m
  PROVE  L[v][t] = L[w][t]
<1>1. Started(B, v) /\ Started(B, w)
  BY ChosenInLog
<1>2. v \in Nat /\ w \in Nat
  BY Numbers
<1>3. CASE v < w
  BY <1>1, <1>3, ChosenStarts
<1>4. CASE w < v
  BY <1>1, <1>4, ChosenStarts
<1>. QED  BY <1>2, <1>3, <1>4

\* A commit-number reached up to view w is in every log of view w, and the
\* log agrees with that of the view that reached it.
LEMMA BelowIs ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, Tables(L, B), MessagesInv(L, B, ns, nt),
         CompleteInv(L, B, ns, nt), NEW w \in View, Started(B, w),
         NEW k \in OpNum, k # 0, NEW u \in Nat, Below(L, B, nt, u, k), u <= w + 1
  PROVE  \E v \in View, n \in k..MaxLog :
           /\ v < u /\ n \in 1..MaxLog /\ Chosen(L, B, nt, n, v) /\ n <= Len(L[w])
           /\ v < w => n <= B[w]
           /\ \A t \in 1..n : L[w][t] = L[v][t]
<1>1. PICK v \in View, n \in k..MaxLog : v < u /\ Chosen(L, B, nt, n, v)
  BY DEF Below
<1>2. n \in 1..MaxLog /\ v \in Nat /\ w \in Nat /\ n \in Nat
  BY Numbers
<1>3. CASE v = w
  BY <1>1, <1>2, <1>3, ChosenInLog
<1>4. CASE v < w
  <2>1. n <= B[w] /\ \A t \in 1..n : L[w][t] = L[v][t]
    BY <1>1, <1>2, <1>4, ChosenStarts
  <2>2. n <= Len(L[w])
    BY <1>2, <2>1, TableTypes
  <2>. QED  BY <1>1, <1>2, <2>1, <2>2
<1>. QED  BY <1>1, <1>2, <1>3, <1>4

LEMMA BelowLess ==
  ASSUME NEW L, NEW B, NEW nt, NEW u \in Nat, NEW k \in Nat, Below(L, B, nt, u, k),
         NEW x \in Nat, u <= x, NEW j \in Nat, j <= k
  PROVE  Below(L, B, nt, x, j)
<1>1. CASE k = 0
  BY <1>1 DEF Below
<1>2. CASE k # 0
  <2>1. PICK v \in View, n \in k..MaxLog : v < u /\ Chosen(L, B, nt, n, v)
    BY <1>2 DEF Below
  <2>2. v < x /\ n \in j..MaxLog
    BY <2>1, Numbers, Constants
  <2>. QED  BY <2>1, <2>2 DEF Below
<1>. QED  BY <1>1, <1>2

-----------------------------------------------------------------------------
(***************************************************************************)
(* A later state: views rose; views started, and their logs and the        *)
(* messages were added to; and no replica accepted anything in a view it   *)
(* had left.                                                               *)
(***************************************************************************)
Extends(L, B, M, C) ==
  /\ Tables(L, B) /\ Tables(M, C)
  /\ \A v \in View :
       /\ Len(L[v]) <= Len(M[v]) /\ \A t \in 1..Len(L[v]) : M[v][t] = L[v][t]
       /\ Started(B, v) => C[v] = B[v]

Later(L, B, ns, nt, M, C, ms, mt) ==
  /\ Extends(L, B, M, C)
  /\ nt \subseteq mt
  /\ \A q \in Replica : /\ ns[q].view \in View /\ ms[q].view \in View
                        /\ ms[q].view >= ns[q].view
  /\ \A q \in Replica, v \in View, n \in 1..MaxLog :
       (v < ns[q].view /\ Accepted(M, C, mt, q, n, v)) => Accepted(L, B, nt, q, n, v)

LEMMA AcceptedStays ==
  ASSUME NEW L, NEW B, NEW nt, NEW M, NEW C, NEW mt, Extends(L, B, M, C), nt \subseteq mt,
         NEW q, NEW n \in 1..MaxLog, NEW v \in View, Accepted(L, B, nt, q, n, v)
  PROVE  Accepted(M, C, mt, q, n, v)
<1>1. CASE q = Primary(v) /\ Started(B, v) /\ n <= Len(L[v])
  <2>1. Started(C, v) /\ Len(L[v]) <= Len(M[v])
    BY <1>1 DEF Extends, Started
  <2>2. n <= Len(M[v])
    BY <1>1, <2>1, TableTypes DEF Extends
  <2>. QED  BY <1>1, <2>1, <2>2 DEF Accepted
<1>2. CASE \E x \in n..MaxLog : Ok(q, v, x) \in nt
  BY <1>2 DEF Accepted
<1>. QED  BY <1>1, <1>2 DEF Accepted

LEMMA ChosenStays ==
  ASSUME NEW L, NEW B, NEW nt, NEW M, NEW C, NEW mt, Extends(L, B, M, C), nt \subseteq mt,
         NEW n \in 1..MaxLog, NEW v \in View, Chosen(L, B, nt, n, v)
  PROVE  Chosen(M, C, mt, n, v)
BY AcceptedStays DEF Chosen

LEMMA BelowStays ==
  ASSUME NEW L, NEW B, NEW nt, NEW M, NEW C, NEW mt, Extends(L, B, M, C), nt \subseteq mt,
         NEW u, NEW k \in OpNum, Below(L, B, nt, u, k)
  PROVE  Below(M, C, mt, u, k)
<1>1. CASE k = 0
  BY <1>1 DEF Below
<1>2. CASE k # 0
  <2>1. PICK v \in View, n \in k..MaxLog : v < u /\ Chosen(L, B, nt, n, v)
    BY <1>2 DEF Below
  <2>2. n \in 1..MaxLog
    BY <1>2, Numbers
  <2>. QED  BY <2>1, <2>2, ChosenStays DEF Below
<1>. QED  BY <1>1, <1>2

LEMMA DeadStays ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW M, NEW C, NEW ms, NEW mt,
         Later(L, B, ns, nt, M, C, ms, mt),
         NEW n \in 1..MaxLog, NEW v \in View, Dead(L, B, ns, nt, n, v)
  PROVE  Dead(M, C, ms, mt, n, v)
<1>1. PICK Q \in Quorum : \A q \in Q : ns[q].view > v /\ ~ Accepted(L, B, nt, q, n, v)
  BY DEF Dead
<1>2. Q \subseteq Replica
  BY DEF Quorum
<1>3. ASSUME NEW q \in Q PROVE ms[q].view > v /\ ~ Accepted(M, C, mt, q, n, v)
  BY <1>1, <1>2, <1>3, Numbers DEF Later
<1>. QED  BY <1>3 DEF Dead

LEMMA InViewStays ==
  ASSUME NEW L, NEW B, NEW M, NEW C, Extends(L, B, M, C), NEW l \in Log, NEW v,
         InView(L, B, l, v)
  PROVE  InView(M, C, l, v)
<1>1. v \in View
  BY DEF InView, Started
<1>2. /\ Len(l) \in Nat /\ Len(L[v]) \in Nat /\ Len(M[v]) \in Nat /\ B[v] \in Int
  BY <1>1, LogTypes, TableTypes DEF Extends
<1>3. Started(C, v) /\ C[v] = B[v]
  BY <1>1 DEF InView, Started, Extends
<1>. QED  BY <1>1, <1>2, <1>3 DEF InView, Extends

LEMMA CoversStays ==
  ASSUME NEW L, NEW B, NEW M, NEW C, Extends(L, B, M, C), NEW l, NEW w,
         NEW n \in 1..MaxLog, NEW v \in View, Covers(L, l, w, n, v)
  PROVE  Covers(M, l, w, n, v)
<1>1. Len(L[v]) \in Nat /\ Len(M[v]) \in Nat /\ n \in Nat
  BY TableTypes, Numbers DEF Extends
<1>. QED  BY <1>1 DEF Covers, Extends

\* What a replica's log brings to view u stays true once it is in view u.
LEMMA BringsStays ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW M, NEW C, NEW ms, NEW mt,
         Later(L, B, ns, nt, M, C, ms, mt),
         NEW i \in Replica, NEW u \in Nat, NEW l, NEW w, u <= ns[i].view,
         Brings(L, B, ns, nt, i, u, l, w)
  PROVE  Brings(M, C, ms, mt, i, u, l, w)
<1>. SUFFICES ASSUME NEW v \in View, NEW n \in 1..MaxLog, v < u, Accepted(M, C, mt, i, n, v)
              PROVE  Dead(M, C, ms, mt, n, v) \/ Covers(M, l, w, n, v)
  BY DEF Brings
<1>1. Accepted(L, B, nt, i, n, v)
  BY Numbers DEF Later
<1>2. Dead(L, B, ns, nt, n, v) \/ Covers(L, l, w, n, v)
  BY <1>1 DEF Brings
<1>. QED  BY <1>2, DeadStays, CoversStays DEF Later
=============================================================================
