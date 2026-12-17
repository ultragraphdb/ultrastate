------------------------------ MODULE VsrMoves ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* What a step of replica p asks for: if p's new state, its new messages   *)
(* and the view it may start satisfy the invariant, all the rest does.     *)
(***************************************************************************)
EXTENDS VsrViews

\* Only replica p changes, and only messages are added. A PrepareOk added is
\* p's own, of the view it is then normal in.
Follows(ns, nt, ms, mt, p) ==
  /\ ns \in [Replica -> Node] /\ ms \in [Replica -> Node]
  /\ nt \subseteq mt /\ mt \subseteq Message
  /\ \A q \in Replica : q # p => ms[q] = ns[q]
  /\ ms[p].view >= ns[p].view /\ ms[p].nonce >= ns[p].nonce
  /\ (ms[p].view = ns[p].view /\ ms[p].status = "viewChange") => ns[p].status = "viewChange"
  /\ (ms[p].nonce = ns[p].nonce /\ ms[p].status = "recovering") => ns[p].status = "recovering"
  /\ \A q \in Replica, v \in View, x \in 1..MaxLog : Ok(q, v, x) \in mt =>
       Ok(q, v, x) \in nt \/ (q = p /\ v = ms[p].view /\ ms[p].status = "normal")

\* The tables change at most for the view that p is primary of.
Grows(L, B, M, C, ms, p) ==
  /\ Extends(L, B, M, C)
  /\ \A v \in View : \/ M[v] = L[v] /\ C[v] = B[v]
                     \/ Primary(v) = p /\ v = ms[p].view /\ ms[p].status = "normal"

LEMMA FollowsTypes ==
  ASSUME NEW ns, NEW nt, NEW ms, NEW mt, NEW p \in Replica, Follows(ns, nt, ms, mt, p),
         NEW q \in Replica
  PROVE  /\ ns[q] \in Node /\ ms[q] \in Node
         /\ ns[q].view \in View /\ ms[q].view \in View
         /\ ns[q].view \in Nat /\ ms[q].view \in Nat /\ ms[q].view >= ns[q].view
         /\ ns[q].nonce \in Nat /\ ms[q].nonce \in Nat /\ ms[q].nonce >= ns[q].nonce
         /\ (ms[q].view = ns[q].view /\ ms[q].status = "viewChange")
              => ns[q].status = "viewChange"
         /\ (ms[q].nonce = ns[q].nonce /\ ms[q].status = "recovering")
              => ns[q].status = "recovering"
<1>1. ns[q] \in Node /\ ms[q] \in Node
  BY DEF Follows
<1>2. /\ ns[q].view \in View /\ ms[q].view \in View
      /\ ns[q].nonce \in OptNonce /\ ms[q].nonce \in OptNonce
  BY <1>1, NodeTypes
<1>3. /\ ns[q].view \in Nat /\ ms[q].view \in Nat
      /\ ns[q].nonce \in Nat /\ ms[q].nonce \in Nat
  BY <1>2, Numbers
<1>4. CASE q = p
  BY <1>1, <1>2, <1>3, <1>4 DEF Follows
<1>5. CASE q # p
  <2>1. ms[q] = ns[q]
    BY <1>5 DEF Follows
  <2>. QED  BY <1>1, <1>2, <1>3, <2>1
<1>. QED  BY <1>4, <1>5

LEMMA HoldsTypes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com)
  PROVE  /\ ns \in [Replica -> Node] /\ nt \subseteq Message /\ Tables(L, B)
         /\ MessagesInv(L, B, ns, nt) /\ CompleteInv(L, B, ns, nt)
         /\ \A q \in Replica :
              /\ ns[q] \in Node /\ ns[q].me = q /\ ReplicaOk(L, B, nt, q, ns[q])
              /\ ns[q].view \in View /\ ns[q].view \in Nat
BY NodeTypes, Numbers DEF Holds, Types, ReplicasInv, ReplicaOk

LEMMA SameTables ==
  ASSUME NEW L, NEW B, NEW ms, NEW p, Tables(L, B)
  PROVE  Grows(L, B, L, B, ms, p) /\ Extends(L, B, L, B)
<1>1. \A v \in View : Len(L[v]) \in Nat
  BY TableTypes
<1>. QED  BY <1>1 DEF Grows, Extends

LEMMA NewAccept ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW M, NEW C, NEW ms, NEW mt, NEW p \in Replica,
         Follows(ns, nt, ms, mt, p), Grows(L, B, M, C, ms, p),
         NEW q \in Replica, NEW n \in 1..MaxLog, NEW v \in View, Accepted(M, C, mt, q, n, v)
  PROVE  \/ Accepted(L, B, nt, q, n, v)
         \/ q = p /\ v = ms[p].view /\ ms[p].status = "normal"
<1>1. CASE q = Primary(v) /\ Started(C, v) /\ n <= Len(M[v])
  BY <1>1 DEF Grows, Accepted, Started
<1>2. ASSUME NEW x \in n..MaxLog, Ok(q, v, x) \in mt
      PROVE  Ok(q, v, x) \in nt \/ (q = p /\ v = ms[p].view /\ ms[p].status = "normal")
  <2>1. x \in 1..MaxLog
    BY Constants
  <2>. QED  BY <1>2, <2>1 DEF Follows
<1>. QED  BY <1>1, <1>2 DEF Accepted

LEMMA MovesLater ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW M, NEW C, NEW ms, NEW mt, NEW p \in Replica,
         Follows(ns, nt, ms, mt, p), Grows(L, B, M, C, ms, p)
  PROVE  Later(L, B, ns, nt, M, C, ms, mt)
<1>1. \A q \in Replica : /\ ns[q].view \in View /\ ms[q].view \in View
                         /\ ms[q].view >= ns[q].view
  BY FollowsTypes
<1>2. ASSUME NEW q \in Replica, NEW v \in View, NEW n \in 1..MaxLog, v < ns[q].view,
             Accepted(M, C, mt, q, n, v)
      PROVE  Accepted(L, B, nt, q, n, v)
  BY <1>1, <1>2, NewAccept, Numbers
<1>. QED  BY <1>1, <1>2 DEF Later, Grows, Follows

-----------------------------------------------------------------------------
(***************************************************************************)
(* What held of a replica and of a message holds still.                    *)
(***************************************************************************)
LEMMA ReplicaStays ==
  ASSUME NEW L, NEW B, NEW nt, NEW M, NEW C, NEW mt, Extends(L, B, M, C), nt \subseteq mt,
         NEW q \in Replica, NEW s \in Node, ReplicaOk(L, B, nt, q, s),
         \A v \in View : (Primary(v) = q /\ s.view = v) => M[v] = L[v],
         \A v \in View, x \in 1..MaxLog : Ok(q, v, x) \in mt => Ok(q, v, x) \in nt
  PROVE  ReplicaOk(M, C, mt, q, s)
<1>0. /\ s.view \in View /\ s.view \in Nat /\ s.log \in Log /\ s.commit \in OpNum
      /\ s.lastNormal \in View /\ s.acked \in [Replica -> OpNum] /\ s.dvcLog \in Log
      /\ s.dvcCommit \in OpNum /\ s.recLog \in Log /\ s.recView \in OptView
      /\ s.recCommit \in OptCommit /\ s.status \in Status
  BY NodeTypes, Numbers
<1>1. ASSUME s.status # "recovering"
      PROVE  /\ InView(M, C, s.log, s.lastNormal)
             /\ s.commit <= Len(s.log) /\ Below(M, C, mt, s.lastNormal + 1, s.commit)
  BY <1>0, <1>1, InViewStays, BelowStays DEF ReplicaOk
<1>2. ASSUME s.status = "normal" PROVE NormalOk(M, C, mt, q, s)
  <2>1. NormalOk(L, B, nt, q, s)
    BY <1>2 DEF ReplicaOk
  <2>2. ASSUME Primary(s.view) = q, NEW j \in Replica, NEW n \in 1..MaxLog, j # q,
               n <= s.acked[j]
        PROVE  Accepted(M, C, mt, j, n, s.view)
    BY <1>0, <2>1, <2>2, AcceptedStays DEF NormalOk
  <2>. QED  BY <1>0, <2>1, <2>2 DEF NormalOk
<1>3. ASSUME s.status = "viewChange" PROVE ChangeOk(M, C, mt, q, s)
  BY <1>0, <1>3, InViewStays, BelowStays DEF ReplicaOk, ChangeOk
<1>4. ASSUME s.status = "recovering" PROVE RecoveringOk(M, C, mt, q, s)
  <2>1. RecoveringOk(L, B, nt, q, s)
    BY <1>4 DEF ReplicaOk
  <2>2. ASSUME s.recCommit # NoCommit
        PROVE  RestoresOk(M, C, mt, q, s.recLog, s.recCommit, s.recView)
    <3>1. RestoresOk(L, B, nt, q, s.recLog, s.recCommit, s.recView)
      BY <2>1, <2>2 DEF RecoveringOk
    <3>2. s.recView \in View /\ s.recCommit \in OpNum
      BY <1>0, <2>2, <3>1, Numbers DEF RestoresOk, InView, Started
    <3>. QED  BY <1>0, <3>1, <3>2, InViewStays, BelowStays DEF RestoresOk
  <2>. QED  BY <2>1, <2>2 DEF RecoveringOk
<1>. QED  BY <1>1, <1>2, <1>3, <1>4 DEF ReplicaOk

LEMMA MessageStays ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW M, NEW C, NEW ms, NEW mt, NEW p \in Replica,
         Follows(ns, nt, ms, mt, p), Grows(L, B, M, C, ms, p),
         NEW m \in Message, MessageOk(L, B, ns, nt, m)
  PROVE  MessageOk(M, C, ms, mt, m)
<1>1. Later(L, B, ns, nt, M, C, ms, mt) /\ Extends(L, B, M, C) /\ nt \subseteq mt
  BY MovesLater DEF Grows, Follows
<1>2. \A q \in Replica :
        /\ ns[q].view \in Nat /\ ms[q].view \in Nat /\ ms[q].view >= ns[q].view
        /\ ns[q].nonce \in Nat /\ ms[q].nonce \in Nat /\ ms[q].nonce >= ns[q].nonce
        /\ (ms[q].view = ns[q].view /\ ms[q].status = "viewChange") => ns[q].status = "viewChange"
        /\ (ms[q].nonce = ns[q].nonce /\ ms[q].status = "recovering")
             => ns[q].status = "recovering"
  BY FollowsTypes
<1>3. m.tag = "Prepare" =>
       /\ Started(C, m.v) /\ m.n <= Len(M[m.v]) /\ M[m.v][m.n] = m.op
       /\ Below(M, C, mt, m.v + 1, m.k)
  <2>. SUFFICES ASSUME m.tag = "Prepare"
                PROVE  /\ Started(C, m.v) /\ m.n <= Len(M[m.v]) /\ M[m.v][m.n] = m.op
                       /\ Below(M, C, mt, m.v + 1, m.k)
    OBVIOUS
  <2>1. /\ Started(B, m.v) /\ m.n <= Len(L[m.v]) /\ L[m.v][m.n] = m.op
        /\ Below(L, B, nt, m.v + 1, m.k) /\ m.v \in View /\ m.n \in 1..MaxLog /\ m.k \in OpNum
    BY MessageTypes DEF MessageOk
  <2>2. m.n \in 1..Len(L[m.v]) /\ Len(L[m.v]) \in Nat /\ Len(M[m.v]) \in Nat
    BY <1>1, <2>1, TableTypes DEF Extends
  <2>. QED  BY <1>1, <2>1, <2>2, BelowStays DEF Extends, Started
<1>4. m.tag = "PrepareOk" =>
       /\ Started(C, m.v) /\ m.n <= Len(M[m.v]) /\ m.to = Primary(m.v)
       /\ ms[m.i].view >= m.v
       /\ ms[m.i].view = m.v => ms[m.i].status # "viewChange"
  <2>. SUFFICES ASSUME m.tag = "PrepareOk"
                PROVE  /\ Started(C, m.v) /\ m.n <= Len(M[m.v]) /\ m.to = Primary(m.v)
                       /\ ms[m.i].view >= m.v
                       /\ ms[m.i].view = m.v => ms[m.i].status # "viewChange"
    OBVIOUS
  <2>1. /\ Started(B, m.v) /\ m.n <= Len(L[m.v]) /\ m.to = Primary(m.v)
        /\ ns[m.i].view >= m.v
        /\ ns[m.i].view = m.v => ns[m.i].status # "viewChange"
    BY DEF MessageOk
  <2>2. m.v \in View /\ m.v \in Nat /\ m.n \in Nat /\ m.i \in Replica
    BY MessageTypes, Numbers
  <2>3. Len(L[m.v]) \in Nat /\ Len(M[m.v]) \in Nat /\ Len(L[m.v]) <= Len(M[m.v])
    BY <1>1, <2>2, TableTypes DEF Extends
  <2>. QED  BY <1>1, <1>2, <2>1, <2>2, <2>3 DEF Extends, Started
<1>5. m.tag = "Commit" => Below(M, C, mt, m.v + 1, m.k)
  BY <1>1, MessageTypes, BelowStays DEF MessageOk
<1>6. m.tag = "DoViewChange" =>
       /\ InView(M, C, m.l, m.vn) /\ m.vn < m.v
       /\ Below(M, C, mt, m.v, m.k)
       /\ ms[m.i].view >= m.v
       /\ Brings(M, C, ms, mt, m.i, m.v, m.l, m.vn)
  <2>. SUFFICES ASSUME m.tag = "DoViewChange"
                PROVE  /\ InView(M, C, m.l, m.vn) /\ m.vn < m.v
                       /\ Below(M, C, mt, m.v, m.k)
                       /\ ms[m.i].view >= m.v
                       /\ Brings(M, C, ms, mt, m.i, m.v, m.l, m.vn)
    OBVIOUS
  <2>1. /\ InView(L, B, m.l, m.vn) /\ m.vn < m.v
        /\ Below(L, B, nt, m.v, m.k)
        /\ ns[m.i].view >= m.v
        /\ Brings(L, B, ns, nt, m.i, m.v, m.l, m.vn)
    BY DEF MessageOk
  <2>2. m.v \in Nat /\ m.l \in Log /\ m.k \in OpNum /\ m.i \in Replica
    BY MessageTypes, Numbers
  <2>3. Brings(M, C, ms, mt, m.i, m.v, m.l, m.vn)
    BY <1>1, <2>1, <2>2, BringsStays
  <2>. QED  BY <1>1, <1>2, <2>1, <2>2, <2>3, InViewStays, BelowStays
<1>7. m.tag = "StartView" =>
       /\ InView(M, C, m.l, m.v) /\ m.k <= Len(m.l)
       /\ Below(M, C, mt, m.v + 1, m.k)
       /\ m.to # Primary(m.v)
  BY <1>1, MessageTypes, InViewStays, BelowStays DEF MessageOk
<1>8. m.tag = "Recovery" => m.x <= ms[m.i].nonce /\ m.to # m.i
  <2>1. m.tag = "Recovery" => m.i \in Replica /\ m.x \in Nat
    BY MessageTypes DEF Nonce
  <2>. QED  BY <1>2, <2>1 DEF MessageOk
<1>9. ASSUME m.tag = "RecoveryResponse"
      PROVE  /\ m.x <= ms[m.to].nonce
             /\ m.k # NoCommit =>
                  /\ InView(M, C, m.l, m.v) /\ m.k <= Len(m.l) /\ Below(M, C, mt, m.v + 1, m.k)
                  /\ Primary(m.v) # m.to
                  /\ (m.x = ms[m.to].nonce /\ ms[m.to].status = "recovering") =>
                       \A n \in 1..MaxLog : Ok(m.to, m.v, n) \in mt => n <= Len(m.l)
  <2>1. m.to \in Replica /\ m.x \in Nat /\ m.l \in Log /\ m.k \in OptCommit /\ m.v \in View
    BY <1>9, MessageTypes DEF Nonce
  <2>2. m.x <= ns[m.to].nonce
    BY <1>9 DEF MessageOk
  <2>3. ASSUME m.k # NoCommit
        PROVE  /\ InView(M, C, m.l, m.v) /\ m.k <= Len(m.l) /\ Below(M, C, mt, m.v + 1, m.k)
               /\ Primary(m.v) # m.to
    BY <1>1, <1>9, <2>1, <2>3, Numbers, InViewStays, BelowStays DEF MessageOk
  <2>4. ASSUME m.k # NoCommit, m.x = ms[m.to].nonce, ms[m.to].status = "recovering",
               NEW n \in 1..MaxLog, Ok(m.to, m.v, n) \in mt
        PROVE  n <= Len(m.l)
    <3>1. ns[m.to].nonce = m.x /\ ns[m.to].status = "recovering"
      BY <1>2, <2>1, <2>2, <2>4
    <3>2. Ok(m.to, m.v, n) \in nt
      BY <2>1, <2>4 DEF Follows
    <3>. QED  BY <1>9, <2>4, <3>1, <3>2 DEF MessageOk
  <2>. QED  BY <1>2, <2>1, <2>2, <2>3, <2>4
<1>. QED  BY <1>3, <1>4, <1>5, <1>6, <1>7, <1>8, <1>9 DEF MessageOk

-----------------------------------------------------------------------------
LEMMA ReplicaMoves ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW M, NEW C, NEW ms, NEW mt, NEW p \in Replica,
         Follows(ns, nt, ms, mt, p), Grows(L, B, M, C, ms, p),
         ReplicaOk(M, C, mt, p, ms[p]),
         \A m \in mt : m \in nt \/ MessageOk(M, C, ms, mt, m),
         ms[p].status # "recovering" =>
           Brings(M, C, ms, mt, p, MaxView + 1, ms[p].log, ms[p].lastNormal),
         ms[p].status = "viewChange" => \A i \in ms[p].dvcFrom :
           /\ ms[i].view >= ms[p].view
           /\ Brings(M, C, ms, mt, i, ms[p].view, ms[p].dvcLog, ms[p].dvcNormal),
         \A u \in View : (Started(C, u) /\ ~ Started(B, u)) =>
           \A v \in View, n \in 1..MaxLog : v < u =>
             \/ Dead(M, C, ms, mt, n, v)
             \/ n <= C[u] /\ n <= Len(M[v]) /\ \A t \in 1..n : M[u][t] = M[v][t]
  PROVE  Holds(M, C, ms, mt, com)
<1>1. /\ Later(L, B, ns, nt, M, C, ms, mt) /\ Extends(L, B, M, C) /\ nt \subseteq mt
      /\ Tables(L, B) /\ Tables(M, C) /\ mt \subseteq Message
      /\ \A q \in Replica : q # p => ms[q] = ns[q]
  BY MovesLater DEF Grows, Follows, Extends
<1>2. \A q \in Replica :
        /\ ns[q] \in Node /\ ReplicaOk(L, B, nt, q, ns[q])
        /\ ns[q].view \in View /\ ns[q].view \in Nat /\ ms[q].view \in Nat
        /\ ms[q].view \in View /\ ms[q].view >= ns[q].view
        /\ (ms[q].view = ns[q].view /\ ms[q].status = "viewChange") => ns[q].status = "viewChange"
  BY HoldsTypes, FollowsTypes
<1>3. Types(ms, mt, com)
  BY DEF Holds, Types, Follows
<1>4. StartsInv(C, ms)
  <2>. SUFFICES ASSUME NEW v \in View, Started(C, v)
                PROVE  /\ ms[Primary(v)].view >= v
                       /\ ms[Primary(v)].view = v => ms[Primary(v)].status # "viewChange"
    BY DEF StartsInv
  <2>1. Primary(v) \in Replica /\ v \in Nat
    BY PrimaryType, Numbers
  <2>2. CASE Started(B, v)
    BY <1>2, <2>1, <2>2 DEF Holds, StartsInv
  <2>3. CASE ~ Started(B, v)
    <3>1. Primary(v) = p /\ v = ms[p].view /\ ms[p].status = "normal"
      BY <2>3 DEF Grows, Started
    <3>. QED  BY <2>1, <3>1
  <2>. QED  BY <2>2, <2>3
<1>5. ReplicasInv(M, C, ms, mt)
  <2>1. ASSUME NEW q \in Replica, q # p PROVE ReplicaOk(M, C, mt, q, ns[q])
    <3>1. \A v \in View : (Primary(v) = q /\ ns[q].view = v) => M[v] = L[v]
      BY <2>1 DEF Grows
    <3>2. \A v \in View, x \in 1..MaxLog : Ok(q, v, x) \in mt => Ok(q, v, x) \in nt
      BY <2>1 DEF Follows
    <3>. QED  BY <1>1, <1>2, <3>1, <3>2, ReplicaStays
  <2>. QED  BY <1>1, <2>1 DEF ReplicasInv
<1>6. MessagesInv(M, C, ms, mt)
  <2>1. ASSUME NEW m \in nt PROVE MessageOk(M, C, ms, mt, m)
    BY <1>1, MessageStays DEF Holds, MessagesInv
  <2>. QED  BY <2>1 DEF MessagesInv
\* What a replica other than p accepted it had accepted before.
<1>7. ASSUME NEW q \in Replica, q # p, NEW u, NEW l, NEW w, Brings(L, B, ns, nt, q, u, l, w)
      PROVE  Brings(M, C, ms, mt, q, u, l, w)
  <2>. SUFFICES ASSUME NEW v \in View, NEW n \in 1..MaxLog, v < u, Accepted(M, C, mt, q, n, v)
                PROVE  Dead(M, C, ms, mt, n, v) \/ Covers(M, l, w, n, v)
    BY DEF Brings
  <2>1. Accepted(L, B, nt, q, n, v)
    BY <1>7, NewAccept
  <2>. QED  BY <1>1, <1>7, <2>1, DeadStays, CoversStays DEF Brings
<1>8. KeepsInv(M, C, ms, mt)
  BY <1>1, <1>7 DEF Holds, KeepsInv
<1>9. GathersInv(M, C, ms, mt)
  <2>. SUFFICES ASSUME NEW q \in Replica, q # p, ns[q].status = "viewChange",
                       NEW i \in ns[q].dvcFrom
                PROVE  /\ ms[i].view >= ns[q].view
                       /\ Brings(M, C, ms, mt, i, ns[q].view, ns[q].dvcLog, ns[q].dvcNormal)
    BY <1>1 DEF GathersInv
  <2>1. /\ ns[i].view >= ns[q].view /\ i \in Replica
        /\ Brings(L, B, ns, nt, i, ns[q].view, ns[q].dvcLog, ns[q].dvcNormal)
    BY <1>2, NodeTypes DEF Holds, GathersInv
  <2>. QED  BY <1>1, <1>2, <2>1, BringsStays
<1>10. CompleteInv(M, C, ms, mt)
  <2>. SUFFICES ASSUME NEW u \in View, Started(B, u), Started(C, u), NEW v \in View,
                       NEW n \in 1..MaxLog, v < u
                PROVE  \/ Dead(M, C, ms, mt, n, v)
                       \/ n <= C[u] /\ n <= Len(M[v]) /\ \A t \in 1..n : M[u][t] = M[v][t]
    BY DEF CompleteInv
  <2>1. \/ Dead(L, B, ns, nt, n, v)
        \/ n <= B[u] /\ n <= Len(L[v]) /\ \A t \in 1..n : L[u][t] = L[v][t]
    BY DEF Holds, CompleteInv
  <2>2. ASSUME n <= B[u], n <= Len(L[v]), \A t \in 1..n : L[u][t] = L[v][t]
        PROVE  n <= C[u] /\ n <= Len(M[v]) /\ \A t \in 1..n : M[u][t] = M[v][t]
    <3>1. /\ Len(L[v]) \in Nat /\ Len(L[u]) \in Nat /\ Len(M[v]) \in Nat /\ n \in Nat
          /\ B[u] \in Int /\ B[u] <= Len(L[u])
      BY <1>1, TableTypes, Numbers
    <3>2. C[u] = B[u] /\ n <= Len(L[u])
      BY <1>1, <2>2, <3>1 DEF Extends
    <3>. QED  BY <1>1, <2>2, <3>1, <3>2 DEF Extends
  <2>. QED  BY <1>1, <2>1, <2>2, DeadStays
<1>11. CommittedInv(M, C, mt, com)
  <2>. SUFFICES ASSUME NEW t \in 1..Len(com)
                PROVE  \E v \in View, n \in t..MaxLog :
                         v <= com[t].view /\ Chosen(M, C, mt, n, v) /\ M[v][t] = com[t].op
    BY DEF CommittedInv
  <2>1. PICK v \in View, n \in t..MaxLog :
               v <= com[t].view /\ Chosen(L, B, nt, n, v) /\ L[v][t] = com[t].op
    BY DEF Holds, CommittedInv
  <2>2. n \in 1..MaxLog /\ t \in Nat /\ t >= 1
    BY Constants
  <2>3. n <= Len(L[v]) /\ Len(L[v]) \in Nat
    BY <1>1, <2>1, <2>2, ChosenInLog, TableTypes DEF Holds
  <2>4. M[v][t] = L[v][t]
    BY <1>1, <2>2, <2>3 DEF Extends
  <2>. QED  BY <1>1, <2>1, <2>2, <2>4, ChosenStays
<1>. QED  BY <1>1, <1>3, <1>4, <1>5, <1>6, <1>8, <1>9, <1>10, <1>11 DEF Holds
=============================================================================
