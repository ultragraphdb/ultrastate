------------------------------ MODULE VsrJoins ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The small steps that accept nothing new keep the invariant: messages    *)
(* are sent, a commit-number rises, a replica joins or gathers a view      *)
(* change, crashes, and gathers its recovery.                              *)
(***************************************************************************)
EXTENDS VsrSteps

LEMMA SameNode ==
  ASSUME NEW ns \in [Replica -> Node], NEW p \in Replica
  PROVE  [ns EXCEPT ![p] = ns[p]] = ns
OBVIOUS

LEMMA MessagesSent ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com), NEW out,
         \A m \in Range(out) :
           m \in Message /\ m.tag # "PrepareOk" /\ MessageOk(L, B, ns, nt, m)
  PROVE  Holds(L, B, ns, nt \cup Range(out), com)
<1>. DEFINE mt == nt \cup Range(out)
<1>1. PICK p : p \in Replica
  BY Group DEF Replica
<1>2. /\ ns \in [Replica -> Node] /\ ns[p] \in Node /\ ns[p].me = p /\ Tables(L, B)
      /\ ReplicaOk(L, B, nt, p, ns[p]) /\ ns[p].view \in Nat /\ nt \subseteq Message
  BY <1>1, HoldsTypes
<1>3. ns[p].nonce \in Nat
  BY <1>2, NodeTypes, Numbers
<1>4. nt \subseteq mt /\ mt \subseteq Message /\ ns = [ns EXCEPT ![p] = ns[p]]
  BY <1>1, <1>2, SameNode
<1>5. ASSUME NEW q, NEW v, NEW x, Ok(q, v, x) \in mt PROVE Ok(q, v, x) \in nt
  BY <1>5 DEF Ok
<1>6. Follows(ns, nt, ns, mt, p)
  BY <1>2, <1>3, <1>4, <1>5 DEF Follows
<1>7. Grows(L, B, L, B, ns, p) /\ Extends(L, B, L, B)
  BY <1>2, SameTables
<1>8. \A m \in mt : m \in nt \/ (m.tag # "PrepareOk" /\ MessageOk(L, B, ns, mt, m))
  BY <1>1, <1>6, <1>7, MessageStays
<1>9. ReplicaOk(L, B, mt, p, ns[p])
  BY <1>1, <1>2, <1>4, <1>5, <1>7, ReplicaStays
<1>10. ns[p].status = "viewChange" => \A i \in ns[p].dvcFrom :
         /\ ns[i].view >= ns[p].view
         /\ Brings(L, B, ns, nt, i, ns[p].view, ns[p].dvcLog, ns[p].dvcNormal)
  BY <1>1 DEF Holds, GathersInv
<1>. HIDE DEF mt, Holds
<1>11. Holds(L, B, ns, mt, com)
  BY <1>1, <1>2, <1>3, <1>4, <1>8, <1>9, <1>10, QuietMoves
<1>. QED  BY <1>11 DEF mt

-----------------------------------------------------------------------------
LEMMA CommitMoves ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW g \in Node, ns[p].status = "normal", g.status = "normal",
         g.me = p, g.nonce = ns[p].nonce, g.view = ns[p].view, g.log = ns[p].log,
         g.lastNormal = ns[p].lastNormal,
         g.commit <= Len(g.log), Below(L, B, nt, g.view + 1, g.commit),
         \A j \in Replica, n \in 1..MaxLog :
           (Primary(g.view) = p /\ j # p /\ n <= g.acked[j]) => Accepted(L, B, nt, j, n, g.view)
  PROVE  Holds(L, B, [ns EXCEPT ![p] = g], nt, com)
<1>1. /\ ReplicaOk(L, B, nt, p, ns[p]) /\ nt \subseteq Message /\ ns[p] \in Node
      /\ ns[p].view \in Nat
  BY HoldsTypes
<1>2. ns[p].nonce \in Nat
  BY <1>1, NodeTypes, Numbers
<1>3. ReplicaOk(L, B, nt, p, g)
  BY <1>1 DEF ReplicaOk, NormalOk
<1>. HIDE DEF Holds
<1>. QED  BY <1>1, <1>2, <1>3, QuietMoves

\* Replica p is in the view change of view g.view, from before or from now on.
LEMMA GatherMoves ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW g \in Node, ns[p].status # "recovering",
         g.status = "viewChange", g.me = p, g.nonce = ns[p].nonce, g.log = ns[p].log,
         g.lastNormal = ns[p].lastNormal, g.commit = ns[p].commit,
         g.view > ns[p].view \/ (g.view = ns[p].view /\ ns[p].status = "viewChange"),
         g.dvcFrom = {} => g.dvcNormal = NoView /\ g.dvcCommit = 0,
         g.dvcFrom # {} =>
           /\ Primary(g.view) = p
           /\ InView(L, B, g.dvcLog, g.dvcNormal) /\ g.dvcNormal < g.view
           /\ Below(L, B, nt, g.view, g.dvcCommit),
         \A i \in g.dvcFrom :
           /\ ns[i].view >= g.view \/ i = p
           /\ Brings(L, B, ns, nt, i, g.view, g.dvcLog, g.dvcNormal)
  PROVE  Holds(L, B, [ns EXCEPT ![p] = g], nt, com)
<1>. DEFINE ms == [ns EXCEPT ![p] = g]
<1>1. /\ ReplicaOk(L, B, nt, p, ns[p]) /\ nt \subseteq Message /\ ns[p] \in Node
      /\ ns[p].view \in Nat /\ ns \in [Replica -> Node]
  BY HoldsTypes
<1>2. /\ ns[p].nonce \in Nat /\ ns[p].lastNormal \in Nat /\ g.view \in Nat
      /\ ns[p].status \in Status
  BY <1>1, NodeTypes, Numbers
<1>3. g.lastNormal < g.view
  BY <1>1, <1>2 DEF ReplicaOk, NormalOk, ChangeOk, Status
<1>4. ReplicaOk(L, B, nt, p, g)
  BY <1>1, <1>3 DEF ReplicaOk, ChangeOk
<1>5. \A i \in g.dvcFrom :
        /\ ms[i].view >= g.view
        /\ Brings(L, B, ns, nt, i, g.view, g.dvcLog, g.dvcNormal)
  <2>. SUFFICES ASSUME NEW i \in g.dvcFrom PROVE ms[i].view >= g.view
    OBVIOUS
  <2>1. i \in Replica
    BY NodeTypes
  <2>2. CASE i = p
    BY <1>1, <1>2, <2>2
  <2>3. CASE i # p
    BY <1>1, <2>1, <2>3
  <2>. QED  BY <2>2, <2>3
<1>. HIDE DEF Holds, ms
<1>6. Holds(L, B, ms, nt, com)
  BY <1>1, <1>2, <1>4, <1>5, QuietMoves DEF ms
<1>. QED  BY <1>6 DEF ms

LEMMA CrashMoves ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW g \in Node, g.status = "recovering",
         g.me = p, g.view = ns[p].view, g.log = <<>>, g.commit = 0,
         \/ g.nonce = ns[p].nonce + 1
         \/ g.nonce = ns[p].nonce /\ ns[p].status = "recovering",
         g.recCommit # NoCommit =>
           g.recView >= g.view /\ RestoresOk(L, B, nt, p, g.recLog, g.recCommit, g.recView)
  PROVE  Holds(L, B, [ns EXCEPT ![p] = g], nt, com)
<1>1. nt \subseteq Message /\ ns[p] \in Node /\ ns[p].view \in Nat
  BY HoldsTypes
<1>2. ns[p].nonce \in Nat
  BY <1>1, NodeTypes, Numbers
<1>3. ReplicaOk(L, B, nt, p, g)
  BY DEF ReplicaOk, RecoveringOk
<1>. HIDE DEF Holds
<1>. QED  BY <1>1, <1>2, <1>3, QuietMoves

-----------------------------------------------------------------------------
LEMMA SettledIs ==
  ASSUME NEW s \in Node
  PROVE  /\ Settled(s) \in Node
         /\ Settled(s).me = s.me /\ Settled(s).nonce = s.nonce /\ Settled(s).view = s.view
         /\ Settled(s).status = s.status /\ Settled(s).log = s.log
         /\ Settled(s).commit = s.commit /\ Settled(s).lastNormal = s.lastNormal
         /\ Settled(s).acked = NoAcks /\ Settled(s).dvcFrom = {} /\ Settled(s).dvcLog = <<>>
         /\ Settled(s).dvcNormal = NoView /\ Settled(s).dvcCommit = 0
         /\ Settled(s).recCommit = NoCommit
<1>1. /\ NoAcks \in [Replica -> OpNum] /\ <<>> \in Log /\ NoView \in OptView
      /\ 0 \in OpNum /\ NoCommit \in OptCommit
  BY Numbers, LogIs, Constants DEF NoAcks, OptView, OptCommit
<1>. QED  BY <1>1 DEF Settled, Node

LEMMA JoinIs ==
  ASSUME NEW s \in Node, NEW v \in View, NEW from \in SUBSET Replica,
         NEW g, g = Join(s, v, from).node
  PROVE  /\ g \in Node /\ g.me = s.me /\ g.nonce = s.nonce /\ g.log = s.log
         /\ g.commit = s.commit /\ g.lastNormal = s.lastNormal
         /\ g.view = v /\ g.status = "viewChange"
         /\ g.dvcFrom = {} /\ g.dvcNormal = NoView /\ g.dvcCommit = 0
<1>. DEFINE z == Settled(s)
<1>1. g = [z EXCEPT !.view = v, !.status = "viewChange", !.svcFrom = from]
  BY DEF Join
<1>2. z \in Node /\ "viewChange" \in Status
  BY SettledIs DEF Status
<1>3. /\ z.me = s.me /\ z.nonce = s.nonce /\ z.log = s.log /\ z.commit = s.commit
      /\ z.lastNormal = s.lastNormal /\ z.dvcFrom = {} /\ z.dvcNormal = NoView
      /\ z.dvcCommit = 0
  BY SettledIs
<1>. HIDE DEF z
<1>. QED  BY <1>1, <1>2, <1>3 DEF Node

LEMMA AsksSent ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW v \in View
  PROVE  Holds(L, B, ns, nt \cup Range(SVCs(p, v)), com)
<1>1. ASSUME NEW m \in Range(SVCs(p, v))
      PROVE  m \in Message /\ m.tag # "PrepareOk" /\ MessageOk(L, B, ns, nt, m)
  <2>1. PICK t \in 1..(N - 1) :
          m = [tag |-> "StartViewChange", to |-> Peer(p, t), v |-> v, i |-> p]
    BY DEF SVCs, Range
  <2>. QED  BY <2>1, PeerType DEF Message, MessageOk
<1>. HIDE DEF Holds
<1>. QED  BY <1>1, MessagesSent

LEMMA JoinGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW v \in View, v > ns[p].view, ns[p].status # "recovering",
         NEW from \in SUBSET Replica, NEW r, r = Join(ns[p], v, from)
  PROVE  Holds(L, B, [ns EXCEPT ![p] = r.node], nt \cup Range(r.out), com)
<1>1. ns[p] \in Node /\ ns[p].me = p
  BY HoldsTypes
<1>2. r.out = SVCs(p, v)
  BY <1>1 DEF Join
<1>. DEFINE g == r.node
<1>3. /\ g \in Node /\ g.me = p /\ g.nonce = ns[p].nonce /\ g.log = ns[p].log
      /\ g.commit = ns[p].commit /\ g.lastNormal = ns[p].lastNormal
      /\ g.view = v /\ g.status = "viewChange"
      /\ g.dvcFrom = {} /\ g.dvcNormal = NoView /\ g.dvcCommit = 0
  BY <1>1, JoinIs
<1>. HIDE DEF g, Holds
<1>4. Holds(L, B, [ns EXCEPT ![p] = g], nt, com)
  BY <1>3, GatherMoves
<1>. QED  BY <1>2, <1>4, AsksSent DEF g
=============================================================================
