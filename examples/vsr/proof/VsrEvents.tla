------------------------------ MODULE VsrEvents -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The events of normal operation and of a recovery keep the invariant,    *)
(* each as a chain of the small steps.                                     *)
(***************************************************************************)
EXTENDS VsrStarts

\* Once replica p took step r, some tables satisfy the invariant.
Goes(ns, nt, com, p, r) ==
  \E M \in [View -> Log], C \in [View -> OpNum \cup {NoView}] :
    Holds(M, C, [ns EXCEPT ![p] = r.node], nt \cup Range(r.out), com)

LEMMA GoesBy ==
  ASSUME NEW M, NEW C, NEW ns, NEW nt, NEW com, NEW p, NEW r,
         Holds(M, C, [ns EXCEPT ![p] = r.node], nt \cup Range(r.out), com)
  PROVE  Goes(ns, nt, com, p, r)
BY DEF Goes, Holds, Tables

\* A step that sends nothing.
LEMMA GoesQuiet ==
  ASSUME NEW M, NEW C, NEW ns, NEW nt, NEW com, NEW p, NEW g,
         Holds(M, C, [ns EXCEPT ![p] = g], nt, com)
  PROVE  Goes(ns, nt, com, p, Quiet(g))
<1>1. Quiet(g).node = g /\ nt \cup Range(Quiet(g).out) = nt
  BY RangeOfFew DEF Quiet
<1>. HIDE DEF Holds
<1>. QED  BY <1>1, GoesBy

LEMMA NothingGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com), NEW p \in Replica
  PROVE  Goes(ns, nt, com, p, Quiet(ns[p]))
<1>1. [ns EXCEPT ![p] = ns[p]] = ns
  BY HoldsTypes, SameNode
<1>. QED  BY <1>1, GoesQuiet

LEMMA MaxMin ==
  ASSUME NEW a \in Nat, NEW b \in Nat
  PROVE  /\ Max(a, b) \in {a, b} /\ Max(a, b) \in Nat /\ Max(a, b) >= a /\ Max(a, b) >= b
         /\ Min(a, b) \in {a, b} /\ Min(a, b) \in Nat /\ Min(a, b) <= a /\ Min(a, b) <= b
BY DEF Max, Min

\* A replica whose status is normal.
LEMMA NormalIs ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com), NEW p \in Replica,
         ns[p].status = "normal"
  PROVE  /\ ns \in [Replica -> Node] /\ ns[p] \in Node /\ ns[p].me = p
         /\ ns[p].view \in View /\ ns[p].view \in Nat /\ ns[p].lastNormal = ns[p].view
         /\ ns[p].log \in Log /\ Len(ns[p].log) \in Nat /\ Len(ns[p].log) \in OpNum
         /\ ns[p].commit \in OpNum /\ ns[p].commit \in Nat
         /\ InView(L, B, ns[p].log, ns[p].view) /\ ns[p].commit <= Len(ns[p].log)
         /\ Below(L, B, nt, ns[p].view + 1, ns[p].commit)
         /\ NormalOk(L, B, nt, p, ns[p])
<1>1. ns \in [Replica -> Node] /\ ns[p] \in Node /\ ns[p].me = p /\ ReplicaOk(L, B, nt, p, ns[p])
  BY HoldsTypes
<1>. QED  BY <1>1, NodeTypes, LogTypes, Numbers DEF ReplicaOk, NormalOk

-----------------------------------------------------------------------------
LEMMA CommitGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW e \in nt, e.tag = "Commit",
         ns[p].status = "normal", e.v = ns[p].view
  PROVE  Goes(ns, nt, com, p, Quiet([ns[p] EXCEPT !.commit =
                                          Max(ns[p].commit, Min(e.k, Len(ns[p].log)))]))
<1>. DEFINE s == ns[p]
            k == Max(s.commit, Min(e.k, Len(s.log)))
            g == [s EXCEPT !.commit = k]
<1>1. /\ s \in Node /\ s.me = p /\ s.view \in Nat /\ Len(s.log) \in Nat /\ Len(s.log) <= MaxLog
      /\ s.commit \in Nat /\ s.commit <= Len(s.log) /\ Below(L, B, nt, s.view + 1, s.commit)
      /\ NormalOk(L, B, nt, p, s)
  BY NormalIs, Numbers
<1>2. e.k \in Nat /\ Below(L, B, nt, s.view + 1, e.k)
  <2>1. e \in Message /\ MessageOk(L, B, ns, nt, e)
    BY HoldsTypes DEF MessagesInv
  <2>. QED  BY <2>1, MessageTypes, Numbers DEF MessageOk
<1>3. k \in Nat /\ k <= Len(s.log) /\ (k <= s.commit \/ k <= e.k)
  BY <1>1, <1>2, MaxMin
<1>4. Below(L, B, nt, s.view + 1, k)
  <2>1. s.view + 1 \in Nat /\ s.view + 1 <= s.view + 1
    BY <1>1
  <2>. HIDE DEF k, s
  <2>. QED  BY <1>1, <1>2, <1>3, <2>1, BelowLess
<1>5. k \in OpNum
  BY <1>1, <1>3, Constants DEF OpNum
<1>. HIDE DEF k
<1>6. /\ g \in Node /\ g.status = "normal" /\ g.me = p /\ g.nonce = s.nonce /\ g.view = s.view
      /\ g.log = s.log /\ g.lastNormal = s.lastNormal /\ g.commit = k /\ g.acked = s.acked
  BY <1>1, <1>5 DEF Node
<1>. HIDE DEF g, Holds
<1>7. Holds(L, B, [ns EXCEPT ![p] = g], nt, com)
  BY <1>1, <1>3, <1>4, <1>6, CommitMoves DEF NormalOk
<1>. QED  BY <1>7, GoesQuiet DEF g, k

LEMMA SendCommitGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, ns[p].status = "normal",
         NEW r, r = [node |-> ns[p],
                     out |-> [t \in 1..(N - 1) |->
                                [tag |-> "Commit", to |-> Peer(p, t), v |-> ns[p].view,
                                 k |-> ns[p].commit]]]
  PROVE  Goes(ns, nt, com, p, r)
<1>1. /\ ns \in [Replica -> Node] /\ ns[p].view \in View /\ ns[p].commit \in OpNum
      /\ Below(L, B, nt, ns[p].view + 1, ns[p].commit)
  BY NormalIs
<1>2. ASSUME NEW m \in Range(r.out)
      PROVE  m \in Message /\ m.tag # "PrepareOk" /\ MessageOk(L, B, ns, nt, m)
  <2>1. PICK t \in 1..(N - 1) : m = [tag |-> "Commit", to |-> Peer(p, t), v |-> ns[p].view,
                                    k |-> ns[p].commit]
    BY DEF Range
  <2>. QED  BY <1>1, <2>1, PeerType DEF Message, MessageOk
<1>3. [ns EXCEPT ![p] = r.node] = ns
  BY <1>1, SameNode
<1>. HIDE DEF Holds
<1>4. Holds(L, B, ns, nt \cup Range(r.out), com)
  BY <1>2, MessagesSent
<1>. QED  BY <1>3, <1>4, GoesBy

-----------------------------------------------------------------------------
(***************************************************************************)
(* The primary counts acknowledgements.                                    *)
(***************************************************************************)
LEMMA Greatest ==
  ASSUME NEW P(_), P(0), NEW m \in Nat
  PROVE  \E n \in 0..m : P(n) /\ \A x \in (n + 1)..m : ~ P(x)
<1>. DEFINE R(i) == \E n \in 0..i : P(n) /\ \A x \in (n + 1)..i : ~ P(x)
<1>1. R(0)
  OBVIOUS
<1>2. ASSUME NEW i \in Nat, R(i) PROVE R(i + 1)
  <2>1. CASE P(i + 1)
    <3>1. i + 1 \in 0..(i + 1) /\ \A x \in (i + 1 + 1)..(i + 1) : ~ P(x)
      OBVIOUS
    <3>. QED  BY <2>1, <3>1
  <2>2. CASE ~ P(i + 1)
    <3>1. PICK n \in 0..i : P(n) /\ \A x \in (n + 1)..i : ~ P(x)
      BY <1>2
    <3>2. \A x \in (n + 1)..(i + 1) : x \in (n + 1)..i \/ x = i + 1
      OBVIOUS
    <3>3. n \in 0..(i + 1)
      OBVIOUS
    <3>. QED  BY <2>2, <3>1, <3>2, <3>3
  <2>. QED  BY <2>1, <2>2
<1>. HIDE DEF R
<1>3. \A i \in Nat : R(i)
  BY <1>1, <1>2, NatInduction, Isa
<1>. QED  BY <1>3 DEF R

LEMMA CommitPointIs ==
  ASSUME NEW p \in Replica, NEW a \in [Replica -> OpNum], NEW len \in Nat
  PROVE  CommitPoint(p, a, len) \in OpNum /\ Acked(p, a, len, CommitPoint(p, a, len))
<1>. DEFINE T == {j \in Replica : j # p /\ a[j] >= 0}
            P(n) == Acked(p, a, len, n)
<1>1. T = Replica \ {p}
  BY Numbers
<1>2. Cardinality(T) = N - 1
  BY <1>1, ReplicaFinite, FS_RemoveElement
<1>3. P(0)
  BY <1>2, Group DEF Acked
<1>. HIDE DEF P
<1>4. \E n \in 0..MaxLog : P(n) /\ \A x \in (n + 1)..MaxLog : ~ P(x)
  BY <1>3, Greatest, Constants, Isa
<1>. QED  BY <1>4 DEF CommitPoint, P, OpNum

LEMMA PrepareOkGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW e \in nt, e.tag = "PrepareOk",
         ns[p].status = "normal", e.v = ns[p].view, Primary(ns[p].view) = p,
         NEW a, a = [ns[p].acked EXCEPT ![e.i] = Max(ns[p].acked[e.i], e.n)]
  PROVE  Goes(ns, nt, com, p,
              Quiet([ns[p] EXCEPT !.acked = a,
                       !.commit = Max(ns[p].commit, CommitPoint(p, a, Len(ns[p].log)))]))
<1>. DEFINE s == ns[p]
            c == CommitPoint(p, a, Len(s.log))
            k == Max(s.commit, c)
            g == [s EXCEPT !.acked = a, !.commit = k]
<1>1. /\ s \in Node /\ s.me = p /\ s.view \in Nat /\ s.view \in View /\ Len(s.log) \in Nat
      /\ s.commit \in Nat /\ s.commit <= Len(s.log) /\ Below(L, B, nt, s.view + 1, s.commit)
      /\ NormalOk(L, B, nt, p, s) /\ Len(s.log) <= MaxLog /\ InView(L, B, s.log, s.view)
      /\ s.acked \in [Replica -> OpNum]
  BY NormalIs, Numbers, NodeTypes
<1>2. e \in Message /\ e.i \in Replica /\ e.n \in 1..MaxLog /\ e.to = Primary(e.v)
  <2>1. e \in Message /\ MessageOk(L, B, ns, nt, e)
    BY HoldsTypes DEF MessagesInv
  <2>. QED  BY <2>1, MessageTypes DEF MessageOk
<1>3. Ok(e.i, s.view, e.n) \in nt
  <2>1. e \in [tag : {"PrepareOk"}, to : Replica, v : View, n : 1..MaxLog, i : Replica]
    BY <1>2 DEF Message
  <2>2. e = [tag |-> "PrepareOk", to |-> e.to, v |-> e.v, n |-> e.n, i |-> e.i]
    BY <2>1
  <2>3. e = Ok(e.i, s.view, e.n)
    BY <1>2, <2>2 DEF Ok
  <2>. QED  BY <2>3
<1>4. /\ s.acked[e.i] \in OpNum /\ s.acked[e.i] \in Nat /\ e.n \in Nat /\ e.n \in OpNum
      /\ Max(s.acked[e.i], e.n) \in {s.acked[e.i], e.n}
  BY <1>1, <1>2, Numbers, MaxMin
<1>5. a \in [Replica -> OpNum]
  BY <1>1, <1>2, <1>4
<1>6. ASSUME NEW j \in Replica, NEW n \in 1..MaxLog, j # p, n <= a[j]
      PROVE  Accepted(L, B, nt, j, n, s.view)
  <2>1. CASE n <= s.acked[j]
    BY <1>1, <1>6, <2>1 DEF NormalOk
  <2>2. CASE j = e.i /\ n <= e.n
    <3>1. e.n \in n..MaxLog
      BY <1>2, <2>2
    <3>. QED  BY <1>3, <2>2, <3>1 DEF Accepted
  <2>. QED  BY <1>1, <1>2, <1>4, <1>6, <2>1, <2>2
<1>7. c \in OpNum /\ c \in Nat /\ Acked(p, a, Len(s.log), c)
  BY <1>1, <1>5, CommitPointIs, Numbers
<1>. HIDE DEF c
<1>8. Below(L, B, nt, s.view + 1, c)
  <2>1. CASE c = 0
    BY <2>1 DEF Below
  <2>2. CASE c # 0
    <3>. DEFINE T == {j \in Replica : j # p /\ a[j] >= c}
                Q == T \cup {p}
    <3>1. c \in 1..MaxLog /\ c <= Len(s.log) /\ Cardinality(T) >= F
      BY <1>7, <2>2, Numbers DEF Acked
    <3>2. T \in SUBSET Replica /\ p \notin T /\ Q \in SUBSET Replica
      OBVIOUS
    <3>3. Cardinality(Q) = Cardinality(T) + 1 /\ Cardinality(T) \in Nat
      BY <3>2, CardinalityOfReplicas, FS_AddElement
    <3>4. Q \in Quorum
      BY <3>1, <3>2, <3>3, Group DEF Quorum
    <3>5. ASSUME NEW q \in Q PROVE Accepted(L, B, nt, q, c, s.view)
      <4>1. CASE q = p
        BY <1>1, <3>1, <4>1 DEF NormalOk, Accepted, InView
      <4>2. CASE q # p
        <5>1. q \in Replica /\ a[q] >= c /\ a[q] \in Nat
          BY <1>5, <4>2, Numbers
        <5>. QED  BY <1>6, <1>7, <3>1, <4>2, <5>1
      <4>. QED  BY <4>1, <4>2
    <3>6. Chosen(L, B, nt, c, s.view)
      BY <3>4, <3>5 DEF Chosen
    <3>. QED  BY <1>1, <3>1, <3>6 DEF Below
  <2>. QED  BY <2>1, <2>2
<1>9. /\ k \in Nat /\ k \in {s.commit, c} /\ k <= Len(s.log) /\ k \in OpNum
      /\ Below(L, B, nt, s.view + 1, k)
  <2>1. k \in {s.commit, c}
    BY <1>1, <1>7, MaxMin
  <2>. QED  BY <1>1, <1>7, <1>8, <2>1, Constants DEF Acked, OpNum
<1>. HIDE DEF k
<1>10. /\ g \in Node /\ g.status = "normal" /\ g.me = p /\ g.nonce = s.nonce /\ g.view = s.view
       /\ g.log = s.log /\ g.lastNormal = s.lastNormal /\ g.commit = k /\ g.acked = a
  BY <1>1, <1>5, <1>9 DEF Node
<1>. HIDE DEF g, Holds
<1>11. Holds(L, B, [ns EXCEPT ![p] = g], nt, com)
  BY <1>6, <1>9, <1>10, CommitMoves
<1>. QED  BY <1>11, GoesQuiet DEF g, k, c
=============================================================================
