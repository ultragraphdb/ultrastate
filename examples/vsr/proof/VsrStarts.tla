------------------------------ MODULE VsrStarts -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The small steps of a replica whose status is normal afterwards keep the *)
(* invariant: it acknowledges its log, takes over a log of its view, and,  *)
(* as the primary, appends an operation or starts the view.                *)
(***************************************************************************)
EXTENDS VsrJoins

LEMMA LogAcked ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, ns[p].status = "normal", Primary(ns[p].view) # p,
         NEW n \in 1..MaxLog, n <= Len(ns[p].log)
  PROVE  Holds(L, B, ns, nt \cup {Ok(p, ns[p].view, n)}, com)
<1>. DEFINE s == ns[p]
            a == Ok(p, s.view, n)
            mt == nt \cup {a}
<1>1. /\ ns \in [Replica -> Node] /\ s \in Node /\ s.me = p /\ Tables(L, B)
      /\ ReplicaOk(L, B, nt, p, s) /\ s.view \in Nat /\ s.view \in View /\ nt \subseteq Message
  BY HoldsTypes
<1>2. /\ s.nonce \in Nat /\ s.log \in Log /\ Len(s.log) \in Nat /\ s.commit \in OpNum
      /\ n \in Nat
  BY <1>1, NodeTypes, LogTypes, Numbers
<1>3. InView(L, B, s.log, s.view) /\ s.lastNormal = s.view
  BY <1>1 DEF ReplicaOk, NormalOk
<1>4. Len(L[s.view]) \in Nat /\ n <= Len(L[s.view]) /\ Started(B, s.view)
  BY <1>1, <1>2, <1>3, TableTypes DEF InView
<1>5. a \in Message /\ nt \subseteq mt /\ mt \subseteq Message
  BY <1>1, PrimaryType DEF Message, Ok
<1>6. ns = [ns EXCEPT ![p] = s]
  BY <1>1, SameNode
<1>7. ASSUME NEW q, NEW v, NEW x, Ok(q, v, x) \in mt
      PROVE  Ok(q, v, x) \in nt \/ (q = p /\ v = s.view /\ x = n)
  BY <1>7 DEF Ok
<1>8. Follows(ns, nt, ns, mt, p)
  BY <1>1, <1>2, <1>5, <1>7 DEF Follows
<1>9. Grows(L, B, L, B, ns, p) /\ Extends(L, B, L, B)
  BY <1>1, SameTables
<1>10. ReplicaOk(L, B, mt, p, s)
  BY <1>1, <1>2, <1>3, <1>5, <1>9, BelowStays DEF ReplicaOk, NormalOk
<1>11. MessageOk(L, B, ns, mt, a)
  BY <1>1, <1>4 DEF MessageOk, Ok
<1>12. ASSUME NEW x \in 1..MaxLog, Accepted(L, B, mt, p, x, s.view)
       PROVE  Dead(L, B, ns, mt, x, s.view) \/ x <= Len(s.log)
  <2>1. CASE Accepted(L, B, nt, p, x, s.view)
    <3>1. Dead(L, B, ns, nt, x, s.view) \/ Covers(L, s.log, s.view, x, s.view)
      <4>1. Brings(L, B, ns, nt, p, MaxView + 1, s.log, s.view)
        BY <1>3 DEF Holds, KeepsInv
      <4>2. s.view < MaxView + 1
        BY <1>1, Numbers, Constants
      <4>. QED  BY <1>1, <2>1, <4>1, <4>2 DEF Brings
    <3>2. Later(L, B, ns, nt, L, B, ns, mt)
      BY <1>8, <1>9, MovesLater
    <3>3. Dead(L, B, ns, nt, x, s.view) => Dead(L, B, ns, mt, x, s.view)
      BY <1>1, <3>2, DeadStays
    <3>. QED  BY <3>1, <3>3 DEF Covers
  <2>2. CASE ~ Accepted(L, B, nt, p, x, s.view)
    <3>1. PICK y \in x..MaxLog : Ok(p, s.view, y) \in mt
      BY <1>12, <2>2 DEF Accepted
    <3>2. y = n
      BY <1>7, <2>2, <3>1 DEF Accepted
    <3>. QED  BY <1>2, <3>1, <3>2
  <2>. QED  BY <2>1, <2>2
<1>. HIDE DEF Holds, mt, a, s
<1>13. /\ \A q \in Replica, v \in View, x \in 1..MaxLog : Ok(q, v, x) \in mt =>
            Ok(q, v, x) \in nt \/ (q = p /\ v = s.view)
       /\ \A m \in mt : m \in nt \/ MessageOk(L, B, ns, mt, m)
  BY <1>7, <1>11 DEF mt
<1>14. Holds(L, B, ns, mt, com)
  BY <1>1, <1>2, <1>4, <1>5, <1>6, <1>9, <1>10, <1>12, <1>13, NormalMoves DEF s
<1>. QED  BY <1>14 DEF mt, a, s

-----------------------------------------------------------------------------
\* Replica p, not the primary, has status normal in view g.view with a log of it.
LEMMA LogTaken ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW g \in Node, g.me = p, g.nonce = ns[p].nonce,
         g.status = "normal", g.view >= ns[p].view, g.lastNormal = g.view,
         Primary(g.view) # p, InView(L, B, g.log, g.view),
         g.commit <= Len(g.log), Below(L, B, nt, g.view + 1, g.commit),
         \A n \in 1..MaxLog : Accepted(L, B, nt, p, n, g.view) =>
           Dead(L, B, ns, nt, n, g.view) \/ n <= Len(g.log)
  PROVE  Holds(L, B, [ns EXCEPT ![p] = g], nt, com)
<1>. DEFINE ms == [ns EXCEPT ![p] = g]
<1>1. /\ ns \in [Replica -> Node] /\ ns[p] \in Node /\ Tables(L, B) /\ nt \subseteq Message
      /\ ns[p].view \in Nat
  BY HoldsTypes
<1>2. ns[p].nonce \in Nat
  BY <1>1, NodeTypes, Numbers
<1>3. Grows(L, B, L, B, ms, p)
  BY <1>1, SameTables
<1>4. Follows(ns, nt, ms, nt, p)
  BY <1>1, <1>2 DEF Follows
<1>5. ReplicaOk(L, B, nt, p, g)
  BY DEF ReplicaOk, NormalOk
<1>6. \A n \in 1..MaxLog : Accepted(L, B, nt, p, n, g.view) =>
        Dead(L, B, ms, nt, n, g.view) \/ n <= Len(g.log)
  BY <1>3, <1>4, DeadStays, MovesLater DEF InView, Started
<1>7. Started(B, g.view)
  BY DEF InView
<1>. HIDE DEF Holds, ms
<1>8. Holds(L, B, ms, nt, com)
  BY <1>1, <1>3, <1>5, <1>6, <1>7, NormalMoves DEF ms
<1>. QED  BY <1>8 DEF ms

LEMMA AppendIs ==
  ASSUME NEW l \in Log, Len(l) < MaxLog, NEW x \in Op
  PROVE  /\ Append(l, x) \in Log /\ Len(Append(l, x)) = Len(l) + 1
         /\ \A t \in 1..Len(l) : Append(l, x)[t] = l[t]
         /\ Append(l, x)[Len(l) + 1] = x
BY LogIs, LogTypes, Constants

\* The primary appends operation x to its log, and so to its view's.
LEMMA EntryAdded ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, ns[p].status = "normal", Primary(ns[p].view) = p,
         Len(ns[p].log) < MaxLog, NEW x \in Op,
         NEW g, g = [ns[p] EXCEPT !.log = Append(ns[p].log, x)],
         NEW M, M = [L EXCEPT ![ns[p].view] = g.log]
  PROVE  /\ Holds(M, B, [ns EXCEPT ![p] = g], nt, com)
         /\ Started(B, ns[p].view) /\ M[ns[p].view] = g.log
         /\ Below(M, B, nt, ns[p].view + 1, ns[p].commit)
<1>. DEFINE s == ns[p]
            v == s.view
            ms == [ns EXCEPT ![p] = g]
<1>1. /\ ns \in [Replica -> Node] /\ s \in Node /\ s.me = p /\ Tables(L, B)
      /\ ReplicaOk(L, B, nt, p, s) /\ v \in Nat /\ v \in View /\ nt \subseteq Message
  BY HoldsTypes
<1>2. /\ s.nonce \in Nat /\ s.log \in Log /\ Len(s.log) \in Nat /\ s.commit \in OpNum
      /\ s.commit \in Nat
  BY <1>1, NodeTypes, LogTypes, Numbers
<1>3. /\ InView(L, B, s.log, v) /\ s.lastNormal = v /\ s.log = L[v] /\ Started(B, v)
      /\ s.commit <= Len(s.log) /\ Below(L, B, nt, v + 1, s.commit)
  BY <1>1 DEF ReplicaOk, NormalOk, InView
<1>4. /\ g.log = Append(s.log, x) /\ g \in Node /\ g.me = p /\ g.nonce = s.nonce /\ g.view = v
      /\ g.status = "normal" /\ g.lastNormal = v /\ g.commit = s.commit /\ g.acked = s.acked
  BY <1>1, <1>2, <1>3, AppendIs DEF Node
<1>5. /\ g.log \in Log /\ Len(g.log) = Len(s.log) + 1
      /\ \A t \in 1..Len(s.log) : g.log[t] = s.log[t]
  BY <1>2, <1>4, AppendIs
<1>6. /\ M[v] = g.log /\ \A w \in View : w # v => M[w] = L[w]
      /\ M \in [View -> Log]
  BY <1>1, <1>5 DEF Tables
<1>7. \A w \in View : /\ L[w] \in Log /\ Len(L[w]) \in Nat /\ B[w] \in Int
                      /\ B[w] <= Len(L[w])
  BY <1>1, TableTypes
<1>. HIDE DEF s, v
<1>8. Tables(M, B)
  <2>. SUFFICES ASSUME NEW w \in View
                PROVE  B[w] <= Len(M[w]) /\ (B[w] = NoView => M[w] = <<>>)
    BY <1>1, <1>6 DEF Tables
  <2>1. CASE w = v
    BY <1>2, <1>3, <1>5, <1>6, <1>7, <2>1 DEF Started
  <2>2. CASE w # v
    BY <1>1, <1>6, <2>2 DEF Tables
  <2>. QED  BY <2>1, <2>2
<1>9. Extends(L, B, M, B)
  <2>. SUFFICES ASSUME NEW w \in View
                PROVE  Len(L[w]) <= Len(M[w]) /\ \A t \in 1..Len(L[w]) : M[w][t] = L[w][t]
    BY <1>1, <1>8 DEF Extends
  <2>1. CASE w = v
    BY <1>2, <1>3, <1>5, <1>6, <2>1
  <2>2. CASE w # v
    BY <1>6, <1>7, <2>2
  <2>. QED  BY <2>1, <2>2
<1>10. ms[p] = g
  BY <1>1
<1>11. Grows(L, B, M, B, ms, p)
  BY <1>4, <1>6, <1>9, <1>10 DEF Grows, s, v
<1>12. Below(M, B, nt, v + 1, s.commit)
  <2>1. nt \subseteq nt /\ Below(L, B, nt, v + 1, s.commit)
    BY <1>3
  <2>. HIDE DEF Below
  <2>. QED  BY <1>2, <1>9, <2>1, BelowStays
<1>13. InView(M, B, g.log, v)
  BY <1>1, <1>2, <1>3, <1>5, <1>6, <1>7 DEF InView
<1>14. ReplicaOk(M, B, nt, p, g)
  <2>1. ASSUME NEW j \in Replica, NEW n \in 1..MaxLog, j # p, n <= g.acked[j]
        PROVE  Accepted(M, B, nt, j, n, v)
    <3>1. Accepted(L, B, nt, j, n, v)
      BY <1>1, <1>4, <2>1 DEF ReplicaOk, NormalOk, s, v
    <3>. QED  BY <1>1, <1>9, <3>1, AcceptedStays
  <2>. QED  BY <1>2, <1>3, <1>4, <1>5, <1>6, <1>12, <1>13, <2>1 DEF ReplicaOk, NormalOk
<1>15. ASSUME NEW n \in 1..MaxLog, Accepted(M, B, nt, p, n, v) PROVE n <= Len(g.log)
  <2>1. CASE n <= Len(M[v])
    BY <1>6, <2>1
  <2>2. ASSUME NEW y \in n..MaxLog, Ok(p, v, y) \in nt PROVE n <= Len(g.log)
    <3>1. MessageOk(L, B, ns, nt, Ok(p, v, y))
      BY <2>2 DEF Holds, MessagesInv
    <3>2. y <= Len(L[v])
      BY <3>1 DEF MessageOk, Ok
    <3>. QED  BY <1>2, <1>3, <1>5, <3>2, Numbers
  <2>. QED  BY <1>15, <2>1, <2>2 DEF Accepted
<1>. HIDE DEF Holds, ms
<1>16. \A q \in Replica, w \in View, y \in 1..MaxLog : Ok(q, w, y) \in nt =>
         Ok(q, w, y) \in nt \/ (q = p /\ w = g.view)
  OBVIOUS
<1>17. Holds(M, B, ms, nt, com)
  BY <1>1, <1>3, <1>4, <1>11, <1>14, <1>15, <1>16, NormalMoves DEF ms, s, v
<1>. QED  BY <1>3, <1>6, <1>12, <1>17 DEF ms, s, v

-----------------------------------------------------------------------------
\* The primary of view u starts it with a log that has all that is not dead.
LEMMA ViewStarted ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, ns[p].status = "viewChange", Primary(ns[p].view) = p,
         NEW g \in Node, g.me = p, g.nonce = ns[p].nonce, g.view = ns[p].view,
         g.status = "normal", g.lastNormal = g.view, g.acked = NoAcks,
         \A v \in View, n \in 1..MaxLog : v < g.view =>
           Dead(L, B, ns, nt, n, v) \/ Covers(L, g.log, g.view, n, v),
         g.commit <= Len(g.log), Below(L, B, nt, g.view, g.commit),
         NEW M, M = [L EXCEPT ![g.view] = g.log],
         NEW C, C = [B EXCEPT ![g.view] = Len(g.log)]
  PROVE  /\ Holds(M, C, [ns EXCEPT ![p] = g], nt, com)
         /\ InView(M, C, g.log, g.view) /\ Below(M, C, nt, g.view + 1, g.commit)
<1>. DEFINE u == g.view
            ms == [ns EXCEPT ![p] = g]
<1>1. /\ ns \in [Replica -> Node] /\ ns[p] \in Node /\ Tables(L, B) /\ nt \subseteq Message
      /\ u \in View /\ u \in Nat
  BY HoldsTypes
<1>2. /\ g.log \in Log /\ Len(g.log) \in OpNum /\ Len(g.log) \in Nat /\ g.commit \in OpNum
      /\ g.commit \in Nat
  BY NodeTypes, LogTypes, Numbers
<1>3. ~ Started(B, u)
  BY <1>1 DEF Holds, StartsInv
<1>4. B[u] = NoView /\ L[u] = <<>>
  BY <1>1, <1>3 DEF Started, Tables
<1>5. /\ M[u] = g.log /\ C[u] = Len(g.log) /\ M \in [View -> Log]
      /\ C \in [View -> OpNum \cup {NoView}]
      /\ \A w \in View : w # u => M[w] = L[w] /\ C[w] = B[w]
  BY <1>1, <1>2 DEF Tables
<1>6. \A w \in View : Len(L[w]) \in Nat
  BY <1>1, TableTypes
<1>. HIDE DEF u
<1>7. Tables(M, C)
  <2>. SUFFICES ASSUME NEW w \in View
                PROVE  C[w] <= Len(M[w]) /\ (C[w] = NoView => M[w] = <<>>)
    BY <1>5 DEF Tables
  <2>1. CASE w = u
    BY <1>2, <1>5, <2>1 DEF NoView
  <2>2. CASE w # u
    BY <1>1, <1>5, <2>2 DEF Tables
  <2>. QED  BY <2>1, <2>2
<1>8. Extends(L, B, M, C)
  <2>. SUFFICES ASSUME NEW w \in View
                PROVE  /\ Len(L[w]) <= Len(M[w]) /\ \A t \in 1..Len(L[w]) : M[w][t] = L[w][t]
                       /\ Started(B, w) => C[w] = B[w]
    BY <1>1, <1>7 DEF Extends
  <2>1. CASE w = u
    <3>1. Len(L[w]) = 0
      BY <1>4, <2>1
    <3>. QED  BY <1>2, <1>3, <1>5, <2>1, <3>1
  <2>2. CASE w # u
    BY <1>5, <1>6, <2>2
  <2>. QED  BY <2>1, <2>2
<1>9. ms[p] = g
  BY <1>1
<1>10. Grows(L, B, M, C, ms, p)
  BY <1>5, <1>8, <1>9 DEF Grows, u
<1>11. Started(C, u) /\ InView(M, C, g.log, u)
  BY <1>1, <1>2, <1>5 DEF InView, Started, NoView
<1>12. Below(M, C, nt, u + 1, g.commit)
  <2>1. Below(L, B, nt, u + 1, g.commit)
    <3>1. u + 1 \in Nat /\ u <= u + 1 /\ g.commit <= g.commit
      BY <1>1, <1>2
    <3>2. Below(L, B, nt, u, g.commit)
      BY DEF u
    <3>. QED  BY <1>1, <1>2, <3>1, <3>2, BelowLess
  <2>2. nt \subseteq nt
    OBVIOUS
  <2>. QED  BY <1>2, <1>8, <2>1, <2>2, BelowStays
<1>13. ReplicaOk(M, C, nt, p, g)
  <2>1. ASSUME NEW j \in Replica, NEW n \in 1..MaxLog PROVE ~ (n <= g.acked[j])
    BY Numbers DEF NoAcks
  <2>. QED  BY <1>5, <1>11, <1>12, <2>1 DEF ReplicaOk, NormalOk, u
<1>14. ASSUME NEW n \in 1..MaxLog, Accepted(M, C, nt, p, n, u) PROVE n <= Len(g.log)
  <2>1. ASSUME NEW y \in n..MaxLog, Ok(p, u, y) \in nt PROVE FALSE
    <3>1. MessageOk(L, B, ns, nt, Ok(p, u, y))
      BY <2>1 DEF Holds, MessagesInv
    <3>. QED  BY <1>3, <3>1 DEF MessageOk, Ok
  <2>. QED  BY <1>5, <1>14, <2>1 DEF Accepted
<1>. HIDE DEF Holds, ms
<1>15. Holds(M, C, ms, nt, com)
  BY <1>1, <1>3, <1>5, <1>10, <1>13, <1>14, NormalMoves DEF ms, u
<1>. QED  BY <1>11, <1>12, <1>15 DEF ms, u
=============================================================================
