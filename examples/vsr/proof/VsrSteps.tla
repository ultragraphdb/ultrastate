------------------------------ MODULE VsrSteps ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The two kinds of step a replica takes. In the first it accepts nothing  *)
(* new, and keeps its log if it keeps any; in the second its status is     *)
(* normal afterwards. Each lemma says what is left to prove of the step.   *)
(***************************************************************************)
EXTENDS VsrHistory

\* The messages a step sends.
LEMMA RangeOfMany ==
  ASSUME NEW T(_), NEW m, m \in Range([t \in 1..(N - 1) |-> T(t)])
  PROVE  \E t \in 1..(N - 1) : m = T(t)
BY DEF Range

LEMMA RangeOfFew == Range(<<>>) = {} /\ \A m : Range(<<m>>) = {m}
<1>1. Range(<<>>) = {}
  BY DEF Range
<1>2. ASSUME NEW m PROVE Range(<<m>>) = {m}
  BY DEF Range
<1>. QED  BY <1>1, <1>2

LEMMA AcceptedView ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW q \in Replica, NEW n \in 1..MaxLog, NEW v \in View, Accepted(L, B, nt, q, n, v)
  PROVE  ns[q].view >= v /\ (ns[q].view = v => ns[q].status # "viewChange")
<1>1. CASE q = Primary(v) /\ Started(B, v)
  BY <1>1 DEF Holds, StartsInv
<1>2. ASSUME NEW x \in n..MaxLog, Ok(q, v, x) \in nt
      PROVE  ns[q].view >= v /\ (ns[q].view = v => ns[q].status # "viewChange")
  <2>1. MessageOk(L, B, ns, nt, Ok(q, v, x))
    BY <1>2 DEF Holds, MessagesInv
  <2>. QED  BY <2>1 DEF MessageOk, Ok
<1>. QED  BY <1>1, <1>2 DEF Accepted

-----------------------------------------------------------------------------
LEMMA QuietMoves ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW g \in Node, NEW ms, ms = [ns EXCEPT ![p] = g],
         NEW mt, nt \subseteq mt, mt \subseteq Message,
         g.view >= ns[p].view, g.nonce >= ns[p].nonce,
         (g.view = ns[p].view /\ g.status = "viewChange") => ns[p].status = "viewChange",
         (g.nonce = ns[p].nonce /\ g.status = "recovering") => ns[p].status = "recovering",
         g.status # "recovering" =>
           /\ ns[p].status # "recovering"
           /\ g.log = ns[p].log /\ g.lastNormal = ns[p].lastNormal,
         ReplicaOk(L, B, mt, p, g),
         \A m \in mt : m \in nt \/ (m.tag # "PrepareOk" /\ MessageOk(L, B, ms, mt, m)),
         g.status = "viewChange" => \A i \in g.dvcFrom :
           /\ ms[i].view >= g.view
           /\ Brings(L, B, ns, nt, i, g.view, g.dvcLog, g.dvcNormal)
  PROVE  Holds(L, B, ms, mt, com)
<1>1. /\ ns \in [Replica -> Node] /\ nt \subseteq Message /\ Tables(L, B)
  BY HoldsTypes
<1>2. ms \in [Replica -> Node] /\ ms[p] = g /\ \A q \in Replica : q # p => ms[q] = ns[q]
  BY <1>1
<1>3. ASSUME NEW q, NEW v, NEW x, Ok(q, v, x) \in mt PROVE Ok(q, v, x) \in nt
  BY <1>3 DEF Ok
<1>4. Follows(ns, nt, ms, mt, p)
  BY <1>1, <1>2, <1>3 DEF Follows
<1>5. Grows(L, B, L, B, ms, p) /\ Extends(L, B, L, B)
  BY <1>1, SameTables
<1>6. ASSUME NEW i, NEW u, NEW l, NEW w, Brings(L, B, ns, nt, i, u, l, w)
      PROVE  Brings(L, B, ms, mt, i, u, l, w)
  <2>. SUFFICES ASSUME NEW v \in View, NEW n \in 1..MaxLog, v < u, Accepted(L, B, mt, i, n, v)
                PROVE  Dead(L, B, ms, mt, n, v) \/ Covers(L, l, w, n, v)
    BY DEF Brings
  <2>1. Accepted(L, B, nt, i, n, v)
    BY <1>3 DEF Accepted
  <2>2. Dead(L, B, ns, nt, n, v) \/ Covers(L, l, w, n, v)
    BY <1>6, <2>1 DEF Brings
  <2>. QED  BY <1>4, <1>5, <2>2, DeadStays, MovesLater
<1>7. ms[p].status # "recovering" =>
        Brings(L, B, ms, mt, p, MaxView + 1, ms[p].log, ms[p].lastNormal)
  BY <1>2, <1>6 DEF Holds, KeepsInv
<1>8. ms[p].status = "viewChange" => \A i \in ms[p].dvcFrom :
        /\ ms[i].view >= ms[p].view
        /\ Brings(L, B, ms, mt, i, ms[p].view, ms[p].dvcLog, ms[p].dvcNormal)
  BY <1>2, <1>6
<1>9. ReplicaOk(L, B, mt, p, ms[p]) /\ \A m \in mt : m \in nt \/ MessageOk(L, B, ms, mt, m)
  BY <1>2
<1>. HIDE DEF Holds
<1>. QED  BY <1>4, <1>5, <1>7, <1>8, <1>9, ReplicaMoves

-----------------------------------------------------------------------------
LEMMA NormalMoves ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW g \in Node, NEW ms, ms = [ns EXCEPT ![p] = g],
         NEW mt, nt \subseteq mt, mt \subseteq Message,
         NEW M, NEW C, Grows(L, B, M, C, ms, p),
         g.status = "normal", g.view >= ns[p].view, g.nonce = ns[p].nonce,
         \A q \in Replica, v \in View, x \in 1..MaxLog : Ok(q, v, x) \in mt =>
           Ok(q, v, x) \in nt \/ (q = p /\ v = g.view),
         ReplicaOk(M, C, mt, p, g),
         \A m \in mt : m \in nt \/ MessageOk(M, C, ms, mt, m),
         \A n \in 1..MaxLog : Accepted(M, C, mt, p, n, g.view) =>
           Dead(M, C, ms, mt, n, g.view) \/ n <= Len(g.log),
         ~ Started(B, g.view) =>
           /\ C[g.view] = Len(g.log)
           /\ \A v \in View, n \in 1..MaxLog : v < g.view =>
                Dead(L, B, ns, nt, n, v) \/ Covers(L, g.log, g.view, n, v)
  PROVE  Holds(M, C, ms, mt, com)
<1>1. /\ ns \in [Replica -> Node] /\ nt \subseteq Message /\ Tables(L, B)
  BY HoldsTypes
<1>2. ms \in [Replica -> Node] /\ ms[p] = g /\ \A q \in Replica : q # p => ms[q] = ns[q]
  BY <1>1
<1>3. /\ ns[p].nonce \in Nat /\ g.view \in View /\ g.view \in Nat /\ g.log \in Log
      /\ Len(g.log) \in Nat /\ ns[p].view \in Nat
  BY <1>1, NodeTypes, LogTypes, Numbers
<1>4. Follows(ns, nt, ms, mt, p)
  BY <1>1, <1>2, <1>3 DEF Follows
<1>5. Later(L, B, ns, nt, M, C, ms, mt) /\ Extends(L, B, M, C)
  BY <1>4, MovesLater DEF Grows
<1>6. g.lastNormal = g.view /\ InView(M, C, g.log, g.view)
  BY DEF ReplicaOk, NormalOk
<1>7. ASSUME NEW v \in View, NEW n \in 1..MaxLog, v < g.view
      PROVE  Dead(M, C, ms, mt, n, v) \/ (Covers(M, g.log, g.view, n, v) /\ n <= C[g.view])
  <2>1. CASE Started(B, g.view)
    <3>1. \/ Dead(L, B, ns, nt, n, v)
          \/ n <= B[g.view] /\ n <= Len(L[v]) /\ \A t \in 1..n : L[g.view][t] = L[v][t]
      BY <1>3, <1>7, <2>1 DEF Holds, CompleteInv
    <3>2. ASSUME n <= B[g.view], n <= Len(L[v]), \A t \in 1..n : L[g.view][t] = L[v][t]
          PROVE  Covers(M, g.log, g.view, n, v) /\ n <= C[g.view]
      <4>1. /\ Len(L[v]) \in Nat /\ Len(L[g.view]) \in Nat /\ Len(M[v]) \in Nat /\ n \in Nat
            /\ B[g.view] \in Int /\ B[g.view] <= Len(L[g.view]) /\ v \in Nat
        BY <1>1, <1>3, <1>5, TableTypes, Numbers DEF Extends
      <4>2. C[g.view] = B[g.view] /\ n <= Len(g.log) /\ n <= Len(M[v])
        BY <1>3, <1>5, <1>6, <2>1, <3>2, <4>1 DEF Extends, InView
      <4>3. ASSUME NEW t \in 1..n PROVE g.log[t] = M[v][t]
        <5>1. g.log[t] = M[g.view][t]
          BY <1>3, <1>6, <4>1, <4>2 DEF InView
        <5>2. M[g.view][t] = L[g.view][t] /\ M[v][t] = L[v][t]
          BY <1>3, <1>5, <3>2, <4>1 DEF Extends
        <5>. QED  BY <3>2, <5>1, <5>2
      <4>. QED  BY <1>3, <1>7, <3>2, <4>1, <4>2, <4>3 DEF Covers
    <3>. QED  BY <1>5, <3>1, <3>2, DeadStays
  <2>2. CASE ~ Started(B, g.view)
    <3>1. Dead(L, B, ns, nt, n, v) \/ Covers(L, g.log, g.view, n, v)
      BY <1>7, <2>2
    <3>2. Covers(L, g.log, g.view, n, v) => n <= C[g.view]
      BY <2>2 DEF Covers
    <3>. QED  BY <1>5, <3>1, <3>2, DeadStays, CoversStays
  <2>. QED  BY <2>1, <2>2
<1>8. Brings(M, C, ms, mt, p, MaxView + 1, g.log, g.lastNormal)
  <2>. SUFFICES ASSUME NEW v \in View, NEW n \in 1..MaxLog, Accepted(M, C, mt, p, n, v)
                PROVE  Dead(M, C, ms, mt, n, v) \/ Covers(M, g.log, g.view, n, v)
    BY <1>6 DEF Brings
  <2>1. v \in Nat /\ v <= g.view
    <3>1. Accepted(L, B, nt, p, n, v) \/ v = g.view
      BY <1>2, <1>4, NewAccept
    <3>2. Accepted(L, B, nt, p, n, v) => ns[p].view >= v
      BY AcceptedView
    <3>. QED  BY <1>3, <3>1, <3>2, Numbers
  <2>2. CASE v < g.view
    BY <1>7, <2>2
  <2>3. CASE v = g.view
    <3>1. Dead(M, C, ms, mt, n, v) \/ n <= Len(g.log)
      BY <2>3
    <3>2. ASSUME n <= Len(g.log) PROVE Covers(M, g.log, g.view, n, v)
      <4>1. Len(M[v]) \in Nat /\ n \in Nat
        BY <1>5, TableTypes, Numbers DEF Extends
      <4>. QED  BY <1>3, <1>6, <2>1, <2>3, <3>2, <4>1 DEF Covers, InView
    <3>. QED  BY <3>1, <3>2
  <2>. QED  BY <1>3, <2>1, <2>2, <2>3
<1>9. ASSUME NEW u \in View, Started(C, u), ~ Started(B, u), NEW v \in View,
             NEW n \in 1..MaxLog, v < u
      PROVE  \/ Dead(M, C, ms, mt, n, v)
             \/ n <= C[u] /\ n <= Len(M[v]) /\ \A t \in 1..n : M[u][t] = M[v][t]
  <2>1. u = g.view
    BY <1>2, <1>9 DEF Grows, Started
  <2>2. Dead(M, C, ms, mt, n, v) \/ (Covers(M, g.log, g.view, n, v) /\ n <= C[g.view])
    BY <1>7, <1>9, <2>1
  <2>3. ASSUME Covers(M, g.log, g.view, n, v), NEW t \in 1..n PROVE M[u][t] = M[v][t]
    <3>1. n \in Nat /\ t \in 1..Len(g.log)
      BY <1>3, <2>3, Numbers DEF Covers
    <3>. QED  BY <1>6, <2>1, <2>3, <3>1 DEF Covers, InView
  <2>. QED  BY <2>1, <2>2, <2>3 DEF Covers
<1>10. /\ ReplicaOk(M, C, mt, p, ms[p])
       /\ ms[p].status # "recovering" =>
            Brings(M, C, ms, mt, p, MaxView + 1, ms[p].log, ms[p].lastNormal)
       /\ ms[p].status = "viewChange" => \A i \in ms[p].dvcFrom :
            /\ ms[i].view >= ms[p].view
            /\ Brings(M, C, ms, mt, i, ms[p].view, ms[p].dvcLog, ms[p].dvcNormal)
  BY <1>2, <1>8
<1>. HIDE DEF Holds
<1>. QED  BY <1>4, <1>9, <1>10, ReplicaMoves
=============================================================================
