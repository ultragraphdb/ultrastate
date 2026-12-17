--------------------------- MODULE VsrViewChange ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The events of a view change keep the invariant: a DoViewChange is sent, *)
(* the new primary gathers them and starts the view, and a StartView       *)
(* arrives.                                                                *)
(***************************************************************************)
EXTENDS VsrRecovery

LEMMA SendChangeGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, ns[p].status = "viewChange"
  PROVE  Goes(ns, nt, com, p, Send(ns[p], DVC(ns[p])))
<1>. DEFINE s == ns[p]
            a == DVC(s)
<1>1. /\ ns \in [Replica -> Node] /\ s \in Node /\ s.me = p /\ ReplicaOk(L, B, nt, p, s)
      /\ s.view \in Nat /\ s.view \in View
  BY HoldsTypes
<1>2. /\ s.log \in Log /\ s.commit \in OpNum /\ s.commit \in Nat /\ s.lastNormal \in View
      /\ s.lastNormal \in Nat
  BY <1>1, NodeTypes, Numbers
<1>3. /\ InView(L, B, s.log, s.lastNormal) /\ s.lastNormal < s.view
      /\ Below(L, B, nt, s.lastNormal + 1, s.commit)
  BY <1>1 DEF ReplicaOk, ChangeOk
<1>4. Below(L, B, nt, s.view, s.commit)
  <2>1. s.lastNormal + 1 \in Nat /\ s.lastNormal + 1 <= s.view /\ s.commit <= s.commit
    BY <1>1, <1>2, <1>3
  <2>. HIDE DEF s
  <2>. QED  BY <1>1, <1>2, <1>3, <2>1, BelowLess
<1>5. Brings(L, B, ns, nt, p, s.view, s.log, s.lastNormal)
  <2>1. Brings(L, B, ns, nt, p, MaxView + 1, s.log, s.lastNormal)
    BY DEF Holds, KeepsInv
  <2>2. \A v \in View : v < MaxView + 1
    BY Numbers, Constants
  <2>. QED  BY <2>1, <2>2 DEF Brings
<1>6. a \in Message /\ a.tag # "PrepareOk"
  BY <1>1, <1>2, PrimaryType DEF Message, DVC
<1>7. MessageOk(L, B, ns, nt, a)
  BY <1>1, <1>3, <1>4, <1>5 DEF MessageOk, DVC
<1>8. Send(s, a).node = s /\ Range(Send(s, a).out) = {a}
  BY RangeOfFew DEF Send
<1>9. [ns EXCEPT ![p] = s] = ns
  BY <1>1, SameNode
<1>. HIDE DEF Holds, s, a
<1>10. Holds(L, B, ns, nt \cup Range(Send(s, a).out), com)
  BY <1>6, <1>7, <1>8, MessagesSent
<1>. QED  BY <1>8, <1>9, <1>10, GoesBy DEF s, a

\* A replica in a view change learns of another that asked for the view.
LEMMA AskedGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, ns[p].status = "viewChange", NEW i \in Replica
  PROVE  Goes(ns, nt, com, p, Quiet([ns[p] EXCEPT !.svcFrom = ns[p].svcFrom \cup {i}]))
<1>. DEFINE s == ns[p]
            g == [s EXCEPT !.svcFrom = s.svcFrom \cup {i}]
<1>1. /\ s \in Node /\ s.me = p /\ ReplicaOk(L, B, nt, p, s) /\ s.svcFrom \in SUBSET Replica
  BY HoldsTypes, NodeTypes
<1>2. /\ g \in Node /\ g.me = p /\ g.nonce = s.nonce /\ g.log = s.log /\ g.commit = s.commit
      /\ g.lastNormal = s.lastNormal /\ g.view = s.view /\ g.status = "viewChange"
      /\ g.dvcFrom = s.dvcFrom /\ g.dvcNormal = s.dvcNormal /\ g.dvcCommit = s.dvcCommit
      /\ g.dvcLog = s.dvcLog
  BY <1>1 DEF Node
<1>3. ChangeOk(L, B, nt, p, s)
  BY <1>1 DEF ReplicaOk
<1>4. \A j \in s.dvcFrom : /\ ns[j].view >= s.view
                           /\ Brings(L, B, ns, nt, j, s.view, s.dvcLog, s.dvcNormal)
  BY DEF Holds, GathersInv
<1>. HIDE DEF g, Holds
<1>5. Holds(L, B, [ns EXCEPT ![p] = g], nt, com)
  BY <1>2, <1>3, <1>4, GatherMoves DEF ChangeOk
<1>. QED  BY <1>5, GoesQuiet DEF g

-----------------------------------------------------------------------------
LEMMA ChangeMessage ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW e \in nt, e.tag = "DoViewChange"
  PROVE  /\ e.v \in View /\ e.v \in Nat /\ e.l \in Log /\ e.vn \in View /\ e.vn \in Nat
         /\ e.k \in OpNum /\ e.k \in Nat /\ e.i \in Replica
         /\ InView(L, B, e.l, e.vn) /\ e.vn < e.v
         /\ Below(L, B, nt, e.v, e.k)
         /\ ns[e.i].view >= e.v
         /\ Brings(L, B, ns, nt, e.i, e.v, e.l, e.vn)
<1>1. e \in Message /\ MessageOk(L, B, ns, nt, e)
  BY HoldsTypes DEF MessagesInv
<1>. QED  BY <1>1, MessageTypes, Numbers DEF MessageOk

\* The first DoViewChange of a later view.
LEMMA FirstChangeGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW e \in nt, e.tag = "DoViewChange",
         ns[p].status # "recovering", Primary(e.v) = p, e.v > ns[p].view,
         NEW r, r = [node |-> [Settled(ns[p]) EXCEPT !.view = e.v, !.status = "viewChange",
                                 !.dvcFrom = {e.i}, !.dvcLog = e.l,
                                 !.dvcNormal = e.vn, !.dvcCommit = e.k],
                     out |-> SVCs(p, e.v)]
  PROVE  Goes(ns, nt, com, p, r)
<1>. DEFINE s == ns[p]
            z == Settled(s)
            g == r.node
<1>1. s \in Node /\ s.me = p
  BY HoldsTypes
<1>2. /\ z \in Node /\ z.me = p /\ z.nonce = s.nonce /\ z.log = s.log /\ z.commit = s.commit
      /\ z.lastNormal = s.lastNormal
  BY <1>1, SettledIs
<1>3. /\ e.v \in View /\ e.l \in Log /\ e.vn \in OptView /\ e.k \in OpNum /\ e.i \in Replica
      /\ "viewChange" \in Status
  BY ChangeMessage DEF OptView, Status
<1>. HIDE DEF z
<1>4. g = [z EXCEPT !.view = e.v, !.status = "viewChange", !.dvcFrom = {e.i}, !.dvcLog = e.l,
                    !.dvcNormal = e.vn, !.dvcCommit = e.k]
  BY DEF z
<1>. HIDE DEF g
<1>5. /\ g \in Node /\ g.me = p /\ g.nonce = s.nonce /\ g.log = s.log /\ g.commit = s.commit
      /\ g.lastNormal = s.lastNormal /\ g.view = e.v /\ g.status = "viewChange"
      /\ g.dvcFrom = {e.i} /\ g.dvcLog = e.l /\ g.dvcNormal = e.vn /\ g.dvcCommit = e.k
  BY <1>2, <1>3, <1>4 DEF Node
<1>6. /\ InView(L, B, e.l, e.vn) /\ e.vn < e.v /\ Below(L, B, nt, e.v, e.k)
      /\ ns[e.i].view >= e.v /\ Brings(L, B, ns, nt, e.i, e.v, e.l, e.vn)
  BY ChangeMessage
<1>. HIDE DEF Holds
<1>7. Holds(L, B, [ns EXCEPT ![p] = g], nt, com)
  BY <1>5, <1>6, GatherMoves
<1>8. Holds(L, B, [ns EXCEPT ![p] = g], nt \cup Range(r.out), com)
  BY <1>3, <1>7, AsksSent
<1>. QED  BY <1>8, GoesBy DEF g

\* The log of the later view, or the longer one of the same view, has all that
\* the other has.
LEMMA BetterBrings ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW i \in Replica, NEW u, NEW l \in Log, NEW w, InView(L, B, l, w),
         Brings(L, B, ns, nt, i, u, l, w),
         NEW m \in Log, NEW x, InView(L, B, m, x),
         x > w \/ (x = w /\ Len(m) >= Len(l))
  PROVE  Brings(L, B, ns, nt, i, u, m, x)
<1>. SUFFICES ASSUME NEW v \in View, NEW n \in 1..MaxLog, v < u, Accepted(L, B, nt, i, n, v),
                     ~ Dead(L, B, ns, nt, n, v)
              PROVE  Covers(L, m, x, n, v)
  BY DEF Brings
<1>1. Covers(L, l, w, n, v)
  BY DEF Brings
<1>2. /\ w \in View /\ x \in View /\ w \in Nat /\ x \in Nat /\ v \in Nat /\ n \in Nat
      /\ Len(l) \in Nat /\ Len(m) \in Nat /\ Len(L[v]) \in Nat /\ B[x] \in Int
  BY LogTypes, TableTypes, HoldsTypes, Numbers DEF InView, Started
<1>3. CASE x = w
  BY <1>1, <1>2, <1>3 DEF Covers, InView
<1>4. CASE x > w
  <2>1. v < x
    BY <1>1, <1>2, <1>4 DEF Covers
  <2>2. n <= B[x] /\ n <= Len(L[v]) /\ \A t \in 1..n : L[x][t] = L[v][t]
    <3>1. Started(B, x) /\ CompleteInv(L, B, ns, nt)
      BY HoldsTypes DEF InView
    <3>. QED  BY <1>2, <2>1, <3>1 DEF CompleteInv
  <2>. QED  BY <1>2, <2>1, <2>2 DEF Covers, InView
<1>. QED  BY <1>3, <1>4

\* A DoViewChange joins those the new primary gathered.
LEMMA GatheredIs ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW e \in nt, e.tag = "DoViewChange",
         ns[p].status = "viewChange", e.v = ns[p].view,
         NEW newer, newer = (\/ e.vn > ns[p].dvcNormal
                             \/ e.vn = ns[p].dvcNormal /\ Len(e.l) > Len(ns[p].dvcLog)),
         NEW l, l = (IF newer THEN e.l ELSE ns[p].dvcLog),
         NEW w, w = (IF newer THEN e.vn ELSE ns[p].dvcNormal),
         NEW k, k = Max(ns[p].dvcCommit, e.k)
  PROVE  /\ l \in Log /\ w \in View /\ w \in Nat /\ k \in OpNum /\ k \in Nat
         /\ InView(L, B, l, w) /\ w < e.v /\ Below(L, B, nt, e.v, k)
         /\ \A i \in ns[p].dvcFrom \cup {e.i} :
              ns[i].view >= e.v /\ Brings(L, B, ns, nt, i, e.v, l, w)
<1>. DEFINE s == ns[p]
<1>1. s \in Node /\ ChangeOk(L, B, nt, p, s)
  BY HoldsTypes DEF ReplicaOk
<1>2. /\ s.dvcFrom \in SUBSET Replica /\ s.dvcLog \in Log /\ s.dvcNormal \in OptView
      /\ s.dvcNormal \in Int /\ s.dvcCommit \in OpNum /\ s.dvcCommit \in Nat
      /\ Len(s.dvcLog) \in Nat
  BY <1>1, NodeTypes, LogTypes, Numbers
<1>3. /\ e.v \in View /\ e.v \in Nat /\ e.l \in Log /\ e.vn \in View /\ e.vn \in Nat
      /\ e.k \in OpNum /\ e.k \in Nat /\ e.i \in Replica
      /\ InView(L, B, e.l, e.vn) /\ e.vn < e.v
      /\ Below(L, B, nt, e.v, e.k)
      /\ ns[e.i].view >= e.v
      /\ Brings(L, B, ns, nt, e.i, e.v, e.l, e.vn)
  BY ChangeMessage
<1>4. Len(e.l) \in Nat
  BY <1>3, LogTypes
<1>5. k \in {s.dvcCommit, e.k}
  BY <1>2, <1>3, MaxMin
<1>6. Below(L, B, nt, e.v, s.dvcCommit)
  BY <1>1 DEF ChangeOk, Below
<1>7. CASE s.dvcFrom = {}
  <2>1. s.dvcNormal = -1
    BY <1>1, <1>7 DEF ChangeOk, NoView
  <2>2. newer
    BY <1>3, <2>1
  <2>. QED  BY <1>2, <1>3, <1>5, <1>6, <1>7, <2>2
<1>8. CASE s.dvcFrom # {}
  <2>1. /\ InView(L, B, s.dvcLog, s.dvcNormal) /\ s.dvcNormal < e.v
        /\ s.dvcNormal \in View /\ s.dvcNormal \in Nat
    BY <1>1, <1>8, Numbers DEF ChangeOk, InView, Started
  <2>2. \A i \in s.dvcFrom :
          ns[i].view >= e.v /\ Brings(L, B, ns, nt, i, e.v, s.dvcLog, s.dvcNormal)
    BY DEF Holds, GathersInv
  <2>3. /\ l \in Log /\ w \in View /\ w \in Nat /\ InView(L, B, l, w) /\ w < e.v
        /\ w > e.vn \/ (w = e.vn /\ Len(l) >= Len(e.l))
        /\ w > s.dvcNormal \/ (w = s.dvcNormal /\ Len(l) >= Len(s.dvcLog))
    BY <1>2, <1>3, <1>4, <2>1
  <2>. HIDE DEF Holds, s
  <2>4. ASSUME NEW i \in s.dvcFrom PROVE Brings(L, B, ns, nt, i, e.v, l, w)
    BY <1>2, <2>1, <2>2, <2>3, BetterBrings
  <2>5. Brings(L, B, ns, nt, e.i, e.v, l, w)
    BY <1>3, <2>3, BetterBrings
  <2>. QED  BY <1>2, <1>3, <1>5, <1>6, <2>2, <2>3, <2>4, <2>5 DEF s
<1>. QED  BY <1>7, <1>8

-----------------------------------------------------------------------------
LEMMA StartsSent ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW v \in View, NEW l \in Log, NEW k \in OpNum,
         InView(L, B, l, v), k <= Len(l), Below(L, B, nt, v + 1, k)
  PROVE  Holds(L, B, ns, nt \cup Range(StartViews(Primary(v), v, l, k)), com)
<1>1. ASSUME NEW m \in Range(StartViews(Primary(v), v, l, k))
      PROVE  m \in Message /\ m.tag # "PrepareOk" /\ MessageOk(L, B, ns, nt, m)
  <2>1. PICK t \in 1..(N - 1) :
          m = [tag |-> "StartView", to |-> Peer(Primary(v), t), v |-> v, l |-> l, k |-> k]
    BY DEF StartViews, Range
  <2>2. Peer(Primary(v), t) \in Replica /\ Peer(Primary(v), t) # Primary(v)
    BY PeerType, PrimaryType
  <2>. QED  BY <2>1, <2>2 DEF Message, MessageOk
<1>. HIDE DEF Holds
<1>. QED  BY <1>1, MessagesSent

LEMMA ChangeGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW e \in nt, e.tag = "DoViewChange",
         ns[p].status = "viewChange", e.v = ns[p].view, Primary(e.v) = p, e.i \notin ns[p].dvcFrom
  PROVE  Goes(ns, nt, com, p, Step(ns[p], e))
<1>. DEFINE s == ns[p]
            from == s.dvcFrom \cup {e.i}
            newer == \/ e.vn > s.dvcNormal
                     \/ e.vn = s.dvcNormal /\ Len(e.l) > Len(s.dvcLog)
            l == IF newer THEN e.l ELSE s.dvcLog
            w == IF newer THEN e.vn ELSE s.dvcNormal
            k == Max(s.dvcCommit, e.k)
            u == s.view
            z == Settled(s)
            g == [z EXCEPT !.status = "normal", !.log = l, !.commit = k, !.lastNormal = u]
            h == [s EXCEPT !.dvcFrom = from, !.dvcLog = l, !.dvcNormal = w, !.dvcCommit = k]
<1>1. /\ ns \in [Replica -> Node] /\ s \in Node /\ s.me = p /\ ReplicaOk(L, B, nt, p, s)
      /\ u \in Nat /\ u \in View /\ s.dvcFrom \in SUBSET Replica
  BY HoldsTypes, NodeTypes
<1>2. Step(s, e) = IF Cardinality(from) >= F + 1 /\ p \in from
                   THEN [node |-> g, out |-> StartViews(p, u, l, k)]
                   ELSE Quiet(h)
  <2>1. Active(s) /\ ~ (Primary(e.v) # s.me \/ e.v < s.view) /\ ~ (e.v > s.view)
    BY <1>1 DEF Active
  <2>. QED  BY <1>1, <2>1 DEF Step
<1>3. /\ l \in Log /\ w \in View /\ w \in Nat /\ k \in OpNum /\ k \in Nat
      /\ InView(L, B, l, w) /\ w < u /\ Below(L, B, nt, u, k)
      /\ \A i \in from : ns[i].view >= u /\ Brings(L, B, ns, nt, i, u, l, w)
      /\ e.i \in Replica
  BY GatheredIs, ChangeMessage
<1>. HIDE DEF newer, l, w, k
<1>4. CASE ~ (Cardinality(from) >= F + 1 /\ p \in from)
  <2>1. /\ h \in Node /\ h.me = p /\ h.nonce = s.nonce /\ h.log = s.log /\ h.commit = s.commit
        /\ h.lastNormal = s.lastNormal /\ h.view = u /\ h.status = "viewChange"
        /\ h.dvcFrom = from /\ h.dvcLog = l /\ h.dvcNormal = w /\ h.dvcCommit = k
    BY <1>1, <1>3 DEF Node, OptView
  <2>. HIDE DEF h, Holds
  <2>2. Holds(L, B, [ns EXCEPT ![p] = h], nt, com)
    BY <1>1, <1>3, <2>1, GatherMoves
  <2>. QED  BY <1>2, <1>4, <2>2, GoesQuiet
<1>5. CASE Cardinality(from) >= F + 1 /\ p \in from
  <2>1. z \in Node /\ z.me = p /\ z.nonce = s.nonce /\ z.view = u /\ z.acked = NoAcks
    BY <1>1, SettledIs
  <2>. HIDE DEF z
  <2>2. /\ g \in Node /\ g.me = p /\ g.nonce = s.nonce /\ g.view = u /\ g.status = "normal"
        /\ g.log = l /\ g.commit = k /\ g.lastNormal = u /\ g.acked = NoAcks
    BY <1>1, <1>3, <2>1 DEF Node, Status
  <2>. HIDE DEF g
  <2>3. from \in Quorum
    BY <1>1, <1>3, <1>5 DEF Quorum
  <2>4. ASSUME NEW v \in View, NEW n \in 1..MaxLog, v < u
        PROVE  Dead(L, B, ns, nt, n, v) \/ Covers(L, l, u, n, v)
    <3>1. CASE \A i \in from : ~ Accepted(L, B, nt, i, n, v)
      <4>1. \A i \in from : ns[i].view > v
        BY <1>1, <1>3, <2>4, HoldsTypes, Numbers
      <4>. QED  BY <2>3, <3>1, <4>1 DEF Dead
    <3>2. ASSUME NEW i \in from, Accepted(L, B, nt, i, n, v)
          PROVE  Dead(L, B, ns, nt, n, v) \/ Covers(L, l, u, n, v)
      <4>1. Dead(L, B, ns, nt, n, v) \/ Covers(L, l, w, n, v)
        BY <1>3, <2>4, <3>2 DEF Brings
      <4>. QED  BY <1>1, <1>3, <2>4, <4>1 DEF Covers
    <3>. QED  BY <3>1, <3>2
  <2>5. k <= Len(l)
    <3>1. CASE k = 0
      BY <1>3, <3>1, LogTypes
    <3>2. CASE k # 0
      <4>1. PICK v \in View, n \in k..MaxLog : v < u /\ Chosen(L, B, nt, n, v)
        BY <1>3, <3>2 DEF Below
      <4>2. n \in 1..MaxLog /\ n \in Nat
        BY <1>3, <3>2, Constants
      <4>3. ~ Dead(L, B, ns, nt, n, v)
        BY <4>1, QuorumsMeet DEF Chosen, Dead
      <4>4. n <= Len(l)
        BY <2>4, <4>1, <4>2, <4>3 DEF Covers
      <4>. QED  BY <1>3, <4>2, <4>4, LogTypes
    <3>. QED  BY <3>1, <3>2
  <2>. DEFINE M == [L EXCEPT ![g.view] = g.log]
              C == [B EXCEPT ![g.view] = Len(g.log)]
              ms == [ns EXCEPT ![p] = g]
  <2>. HIDE DEF Holds
  <2>6. /\ Holds(M, C, ms, nt, com)
        /\ InView(M, C, g.log, g.view) /\ Below(M, C, nt, g.view + 1, g.commit)
    BY <1>3, <2>2, <2>4, <2>5, ViewStarted
  <2>. HIDE DEF M, C
  <2>7. Holds(M, C, ms, nt \cup Range(StartViews(Primary(u), u, l, k)), com)
    BY <1>1, <1>3, <2>2, <2>5, <2>6, StartsSent
  <2>. DEFINE r == [node |-> g, out |-> StartViews(p, u, l, k)]
  <2>8. r.node = g /\ r.out = StartViews(Primary(u), u, l, k)
    OBVIOUS
  <2>. HIDE DEF r
  <2>9. Goes(ns, nt, com, p, r)
    BY <2>7, <2>8, GoesBy
  <2>. QED  BY <1>2, <1>5, <2>9 DEF r
<1>. QED  BY <1>4, <1>5

-----------------------------------------------------------------------------
LEMMA StartGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW e \in nt, e.tag = "StartView", e.to = p,
         ns[p].status # "recovering",
         e.v > ns[p].view \/ (e.v = ns[p].view /\ ns[p].status = "viewChange")
  PROVE  Goes(ns, nt, com, p, Step(ns[p], e))
<1>. DEFINE s == ns[p]
            z == Settled(s)
            k == Max(s.commit, e.k)
            g == [z EXCEPT !.view = e.v, !.status = "normal", !.log = e.l, !.commit = k,
                           !.lastNormal = e.v]
            a == Ok(p, e.v, Len(e.l))
            ms == [ns EXCEPT ![p] = g]
<1>1. /\ ns \in [Replica -> Node] /\ s \in Node /\ s.me = p /\ ReplicaOk(L, B, nt, p, s)
      /\ s.view \in Nat /\ s.view \in View
  BY HoldsTypes
<1>2. Step(s, e) = IF Len(e.l) > k THEN Send(g, a) ELSE Quiet(g)
  <2>1. Active(s)
    BY DEF Active
  <2>. QED  BY <1>1, <2>1 DEF Step, Ok
<1>3. /\ e.v \in View /\ e.v \in Nat /\ e.l \in Log /\ Len(e.l) \in Nat /\ Len(e.l) <= MaxLog
      /\ e.k \in OpNum /\ e.k \in Nat /\ InView(L, B, e.l, e.v) /\ e.k <= Len(e.l)
      /\ Below(L, B, nt, e.v + 1, e.k) /\ Primary(e.v) # p
  <2>1. e \in Message /\ MessageOk(L, B, ns, nt, e)
    BY HoldsTypes DEF MessagesInv
  <2>. QED  BY <2>1, MessageTypes, LogIs, LogTypes, Numbers DEF MessageOk
<1>4. /\ s.commit \in OpNum /\ s.commit \in Nat /\ s.lastNormal \in View /\ s.lastNormal \in Nat
      /\ s.status \in Status
  BY <1>1, NodeTypes, Numbers
<1>5. s.lastNormal < e.v /\ Below(L, B, nt, s.lastNormal + 1, s.commit)
  BY <1>1, <1>3, <1>4 DEF ReplicaOk, NormalOk, ChangeOk, Status
<1>6. s.commit <= Len(e.l)
  <2>1. CASE s.commit = 0
    BY <1>3, <2>1
  <2>2. CASE s.commit # 0
    <3>1. PICK v \in View, n \in s.commit..MaxLog : v < s.lastNormal + 1 /\ Chosen(L, B, nt, n, v)
      BY <1>5, <2>2 DEF Below
    <3>2. n \in 1..MaxLog /\ n \in Nat /\ v < e.v
      BY <1>3, <1>4, <1>5, <2>2, <3>1, Numbers, Constants
    <3>3. n <= B[e.v]
      BY <1>3, <3>1, <3>2, ChosenStarts, HoldsTypes DEF InView
    <3>4. B[e.v] \in Int
      BY <1>3, TableTypes, HoldsTypes
    <3>. QED  BY <1>3, <1>4, <3>2, <3>3, <3>4 DEF InView
  <2>. QED  BY <2>1, <2>2
<1>7. k \in {s.commit, e.k}
  BY <1>3, <1>4, MaxMin
<1>8. Below(L, B, nt, e.v + 1, k) /\ k <= Len(e.l) /\ k \in OpNum /\ k \in Nat
  <2>1. /\ s.lastNormal + 1 \in Nat /\ e.v + 1 \in Nat /\ s.lastNormal + 1 <= e.v + 1
        /\ s.commit <= s.commit
    BY <1>3, <1>4, <1>5
  <2>. HIDE DEF s, k
  <2>2. Below(L, B, nt, e.v + 1, s.commit)
    BY <1>4, <1>5, <2>1, BelowLess
  <2>. QED  BY <1>3, <1>4, <1>6, <1>7, <2>2
<1>. HIDE DEF k
<1>9. z \in Node /\ z.me = p /\ z.nonce = s.nonce
  BY <1>1, SettledIs
<1>. HIDE DEF z
<1>10. /\ g \in Node /\ g.me = p /\ g.nonce = s.nonce /\ g.status = "normal" /\ g.view = e.v
       /\ g.log = e.l /\ g.commit = k /\ g.lastNormal = e.v
  BY <1>3, <1>8, <1>9 DEF Node, Status
<1>. HIDE DEF g
<1>11. ASSUME NEW n \in 1..MaxLog PROVE ~ Accepted(L, B, nt, p, n, e.v)
  BY <1>1, <1>3, AcceptedView
<1>. HIDE DEF Holds
<1>12. Holds(L, B, ms, nt, com)
  BY <1>1, <1>3, <1>8, <1>10, <1>11, LogTaken
<1>13. CASE Len(e.l) > k
  <2>1. ms[p] = g
    BY <1>1
  <2>. HIDE DEF ms
  <2>2. Len(e.l) \in 1..MaxLog
    BY <1>3, <1>8, <1>13
  <2>3. Holds(L, B, ms, nt \cup {a}, com)
    BY <1>3, <1>10, <1>12, <2>1, <2>2, LogAcked
  <2>. HIDE DEF a
  <2>4. Send(g, a).node = g /\ Range(Send(g, a).out) = {a}
    BY RangeOfFew DEF Send
  <2>5. Goes(ns, nt, com, p, Send(g, a))
    BY <2>3, <2>4, GoesBy DEF ms
  <2>. QED  BY <1>2, <1>13, <2>5
<1>14. CASE ~ (Len(e.l) > k)
  BY <1>2, <1>12, <1>14, GoesQuiet
<1>. QED  BY <1>13, <1>14
=============================================================================
