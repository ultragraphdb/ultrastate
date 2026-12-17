----------------------------- MODULE VsrRecovery ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* More events keep the invariant: a client's request, a Prepare, a crash, *)
(* a Recovery and a RecoveryResponse.                                      *)
(***************************************************************************)
EXTENDS VsrEvents

LEMMA RequestGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, ns[p].status = "normal", Primary(ns[p].view) = p,
         Len(ns[p].log) < MaxLog, NEW x \in Op,
         NEW r, r = [node |-> [ns[p] EXCEPT !.log = Append(ns[p].log, x)],
                     out |-> [t \in 1..(N - 1) |->
                                [tag |-> "Prepare", to |-> Peer(p, t), v |-> ns[p].view,
                                 op |-> x, n |-> Len(ns[p].log) + 1, k |-> ns[p].commit]]]
  PROVE  Goes(ns, nt, com, p, r)
<1>. DEFINE s == ns[p]
            g == [s EXCEPT !.log = Append(s.log, x)]
            M == [L EXCEPT ![s.view] = g.log]
            ms == [ns EXCEPT ![p] = g]
<1>1. /\ s \in Node /\ s.view \in View /\ s.log \in Log /\ Len(s.log) \in Nat
      /\ s.commit \in OpNum
  BY NormalIs
<1>2. /\ g.log = Append(s.log, x) /\ Len(g.log) = Len(s.log) + 1 /\ g.log[Len(s.log) + 1] = x
      /\ Len(s.log) + 1 \in 1..MaxLog
  BY <1>1, AppendIs, Constants DEF Node
<1>3. /\ Holds(M, B, ms, nt, com) /\ Started(B, s.view) /\ M[s.view] = g.log
      /\ Below(M, B, nt, s.view + 1, s.commit)
  <2>. HIDE DEF Holds
  <2>. QED  BY EntryAdded
<1>4. r.node = g
  OBVIOUS
<1>. HIDE DEF Holds, g, M, ms
<1>5. ASSUME NEW m \in Range(r.out)
      PROVE  m \in Message /\ m.tag # "PrepareOk" /\ MessageOk(M, B, ms, nt, m)
  <2>1. PICK t \in 1..(N - 1) :
          m = [tag |-> "Prepare", to |-> Peer(p, t), v |-> s.view, op |-> x,
               n |-> Len(s.log) + 1, k |-> s.commit]
    BY DEF Range
  <2>2. m \in Message
    BY <1>1, <1>2, <2>1, PeerType DEF Message
  <2>3. MessageOk(M, B, ms, nt, m)
    BY <1>2, <1>3, <2>1 DEF MessageOk
  <2>. QED  BY <2>1, <2>2, <2>3
<1>6. Holds(M, B, ms, nt \cup Range(r.out), com)
  BY <1>3, <1>5, MessagesSent
<1>. QED  BY <1>4, <1>6, GoesBy DEF ms

LEMMA PrepareGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW e \in nt, e.tag = "Prepare",
         ns[p].status = "normal", e.v = ns[p].view, Primary(ns[p].view) # p,
         e.n = Len(ns[p].log) + 1,
         NEW r, r = Send([ns[p] EXCEPT !.log = Append(ns[p].log, e.op),
                                       !.commit = Max(ns[p].commit, Min(e.k, e.n))],
                         Ok(p, ns[p].view, e.n))
  PROVE  Goes(ns, nt, com, p, r)
<1>. DEFINE s == ns[p]
            k == Max(s.commit, Min(e.k, e.n))
            g == [s EXCEPT !.log = Append(s.log, e.op), !.commit = k]
            ms == [ns EXCEPT ![p] = g]
<1>1. /\ ns \in [Replica -> Node] /\ s \in Node /\ s.me = p /\ s.view \in Nat /\ s.view \in View
      /\ s.log \in Log /\ Len(s.log) \in Nat /\ s.commit \in Nat /\ s.commit <= Len(s.log)
      /\ Below(L, B, nt, s.view + 1, s.commit) /\ s.lastNormal = s.view
      /\ InView(L, B, s.log, s.view)
  BY NormalIs
<1>2. /\ e.k \in Nat /\ e.op \in Op /\ e.n \in 1..MaxLog /\ e.n \in Nat
      /\ Started(B, s.view) /\ e.n <= Len(L[s.view]) /\ L[s.view][e.n] = e.op
      /\ Below(L, B, nt, s.view + 1, e.k)
  <2>1. e \in Message /\ MessageOk(L, B, ns, nt, e)
    BY HoldsTypes DEF MessagesInv
  <2>. QED  BY <2>1, MessageTypes, Numbers DEF MessageOk
<1>3. k \in Nat /\ k <= e.n /\ (k <= s.commit \/ k <= e.k)
  BY <1>1, <1>2, MaxMin
<1>4. Below(L, B, nt, s.view + 1, k) /\ k \in OpNum
  <2>1. s.view + 1 \in Nat /\ s.view + 1 <= s.view + 1 /\ k \in OpNum
    BY <1>1, <1>2, <1>3, Constants DEF OpNum
  <2>. HIDE DEF k, s
  <2>. QED  BY <1>1, <1>2, <1>3, <2>1, BelowLess
<1>. HIDE DEF k
<1>5. /\ Append(s.log, e.op) \in Log /\ Len(Append(s.log, e.op)) = e.n
      /\ \A t \in 1..Len(s.log) : Append(s.log, e.op)[t] = s.log[t]
      /\ Append(s.log, e.op)[e.n] = e.op
  <2>1. e.n = Len(s.log) + 1 /\ Len(s.log) < MaxLog
    BY <1>1, <1>2, Constants
  <2>. HIDE DEF s
  <2>. QED  BY <1>1, <1>2, <2>1, AppendIs
<1>6. /\ g \in Node /\ g.status = "normal" /\ g.me = p /\ g.nonce = s.nonce /\ g.view = s.view
      /\ g.log = Append(s.log, e.op) /\ g.lastNormal = s.view /\ g.commit = k
  BY <1>1, <1>4, <1>5 DEF Node
<1>. HIDE DEF g
<1>7. InView(L, B, g.log, s.view)
  <2>1. \A t \in 1..e.n : t \in 1..Len(s.log) \/ t = e.n
    BY <1>1, <1>2
  <2>2. \A t \in 1..e.n : g.log[t] = L[s.view][t]
    BY <1>1, <1>2, <1>5, <1>6, <2>1 DEF InView
  <2>3. B[s.view] <= e.n
    <3>1. B[s.view] \in Int /\ B[s.view] <= Len(s.log)
      BY <1>1, TableTypes, HoldsTypes DEF InView
    <3>. QED  BY <1>1, <1>2, <3>1
  <2>. QED  BY <1>2, <1>5, <1>6, <2>2, <2>3 DEF InView
<1>8. ASSUME NEW n \in 1..MaxLog, Accepted(L, B, nt, p, n, s.view)
      PROVE  Dead(L, B, ns, nt, n, s.view) \/ n <= Len(g.log)
  <2>1. Brings(L, B, ns, nt, p, MaxView + 1, s.log, s.view)
    BY <1>1 DEF Holds, KeepsInv
  <2>2. s.view < MaxView + 1
    BY <1>1, Numbers, Constants
  <2>3. Dead(L, B, ns, nt, n, s.view) \/ Covers(L, s.log, s.view, n, s.view)
    BY <1>1, <1>8, <2>1, <2>2 DEF Brings
  <2>. QED  BY <1>1, <1>5, <1>6, <2>3 DEF Covers
<1>. HIDE DEF Holds
<1>9. Holds(L, B, ms, nt, com)
  BY <1>1, <1>3, <1>4, <1>5, <1>6, <1>7, <1>8, LogTaken
<1>10. ms[p] = g
  BY <1>1
<1>. HIDE DEF ms
<1>11. Holds(L, B, ms, nt \cup {Ok(p, ms[p].view, e.n)}, com)
  BY <1>2, <1>5, <1>6, <1>9, <1>10, LogAcked
<1>12. r.node = g /\ Range(r.out) = {Ok(p, ms[p].view, e.n)}
  BY <1>6, <1>10, RangeOfFew DEF Send, g, k
<1>. QED  BY <1>11, <1>12, GoesBy DEF ms

-----------------------------------------------------------------------------
LEMMA CrashGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, ns[p].nonce < MaxNonce,
         NEW r, r = [node |-> [Settled(ns[p]) EXCEPT !.nonce = @ + 1, !.view = @,
                                 !.status = "recovering", !.log = <<>>,
                                 !.commit = 0, !.lastNormal = 0],
                     out |-> [t \in 1..(N - 1) |->
                                [tag |-> "Recovery", to |-> Peer(p, t), i |-> p,
                                 x |-> ns[p].nonce + 1]]]
  PROVE  Goes(ns, nt, com, p, r)
<1>. DEFINE s == ns[p]
            z == Settled(s)
            g == r.node
            ms == [ns EXCEPT ![p] = g]
<1>1. ns \in [Replica -> Node] /\ s \in Node /\ s.me = p /\ s.nonce \in Nat /\ s.view \in View
  BY HoldsTypes, NodeTypes, Numbers
<1>2. /\ z \in Node /\ z.me = p /\ z.nonce = s.nonce /\ z.view = s.view
      /\ z.recCommit = NoCommit
  BY <1>1, SettledIs
<1>3. /\ s.nonce + 1 \in OptNonce /\ s.nonce + 1 \in Nonce /\ <<>> \in Log /\ 0 \in OpNum
      /\ 0 \in View /\ "recovering" \in Status
  BY <1>1, LogIs, Numbers, Constants DEF Nonce, OptNonce, Status
<1>. HIDE DEF z
<1>4. g = [z EXCEPT !.nonce = z.nonce + 1, !.view = z.view, !.status = "recovering",
                    !.log = <<>>, !.commit = 0, !.lastNormal = 0]
  BY <1>2 DEF z, Node
<1>. HIDE DEF g
<1>5. /\ g \in Node /\ g.status = "recovering" /\ g.me = p /\ g.view = s.view /\ g.log = <<>>
      /\ g.commit = 0 /\ g.nonce = s.nonce + 1 /\ g.recCommit = NoCommit
  BY <1>2, <1>3, <1>4 DEF Node
<1>. HIDE DEF Holds
<1>6. Holds(L, B, ms, nt, com)
  BY <1>5, CrashMoves
<1>7. ms[p] = g
  BY <1>1
<1>. HIDE DEF ms
<1>8. ASSUME NEW m \in Range(r.out)
      PROVE  m \in Message /\ m.tag # "PrepareOk" /\ MessageOk(L, B, ms, nt, m)
  <2>1. PICK t \in 1..(N - 1) :
          m = [tag |-> "Recovery", to |-> Peer(p, t), i |-> p, x |-> s.nonce + 1]
    BY DEF Range
  <2>2. m \in Message
    BY <1>3, <2>1, PeerType DEF Message
  <2>3. MessageOk(L, B, ms, nt, m)
    BY <1>1, <1>5, <1>7, <2>1, PeerType DEF MessageOk
  <2>. QED  BY <2>1, <2>2, <2>3
<1>9. Holds(L, B, ms, nt \cup Range(r.out), com)
  BY <1>6, <1>8, MessagesSent
<1>. QED  BY <1>9, GoesBy DEF ms, g

LEMMA RecoveryGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW e \in nt, e.tag = "Recovery", e.to = p,
         ns[p].status = "normal",
         NEW a, a = [tag |-> "RecoveryResponse", to |-> e.i, v |-> ns[p].view, x |-> e.x,
                     l |-> IF IsPrimary(ns[p]) THEN ns[p].log ELSE <<>>,
                     k |-> IF IsPrimary(ns[p]) THEN ns[p].commit ELSE NoCommit, j |-> p]
  PROVE  Goes(ns, nt, com, p, Send(ns[p], a))
<1>. DEFINE s == ns[p]
<1>1. /\ ns \in [Replica -> Node] /\ s \in Node /\ s.me = p /\ s.view \in Nat /\ s.view \in View
      /\ s.log \in Log /\ s.commit \in OpNum /\ s.commit <= Len(s.log)
      /\ Below(L, B, nt, s.view + 1, s.commit) /\ InView(L, B, s.log, s.view)
      /\ NormalOk(L, B, nt, p, s)
  BY NormalIs
<1>2. e.i \in Replica /\ e.x \in Nonce /\ e.x <= ns[e.i].nonce /\ e.i # p
  <2>1. e \in Message /\ MessageOk(L, B, ns, nt, e)
    BY HoldsTypes DEF MessagesInv
  <2>. QED  BY <2>1, MessageTypes DEF MessageOk
<1>3. a \in Message
  <2>1. <<>> \in Log /\ NoCommit \in OptCommit /\ s.commit \in OptCommit
    BY <1>1, LogIs, Constants DEF OptCommit
  <2>. QED  BY <1>1, <1>2, <2>1 DEF Message
<1>4. MessageOk(L, B, ns, nt, a)
  <2>1. CASE IsPrimary(s)
    <3>1. Primary(s.view) = p /\ s.log = L[s.view]
      BY <1>1, <2>1 DEF IsPrimary, NormalOk
    <3>2. ASSUME NEW n \in 1..MaxLog, Ok(e.i, s.view, n) \in nt PROVE n <= Len(s.log)
      <4>1. MessageOk(L, B, ns, nt, Ok(e.i, s.view, n))
        BY <3>2 DEF Holds, MessagesInv
      <4>. QED  BY <3>1, <4>1 DEF MessageOk, Ok
    <3>. QED  BY <1>1, <1>2, <2>1, <3>1, <3>2 DEF MessageOk
  <2>2. CASE ~ IsPrimary(s)
    BY <1>2, <2>2 DEF MessageOk
  <2>. QED  BY <2>1, <2>2
<1>5. /\ Send(s, a).node = s /\ Range(Send(s, a).out) = {a} /\ a.tag # "PrepareOk"
      /\ Send(s, a).out = <<a>>
  BY RangeOfFew DEF Send
<1>6. [ns EXCEPT ![p] = s] = ns
  BY <1>1, SameNode
<1>. HIDE DEF Holds, s
<1>7. Holds(L, B, ns, nt \cup Range(Send(s, a).out), com)
  BY <1>3, <1>4, <1>5, MessagesSent
<1>. QED  BY <1>5, <1>6, <1>7, GoesBy DEF s

-----------------------------------------------------------------------------
LEMMA ResponseGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW e \in nt, e.tag = "RecoveryResponse", e.to = p,
         ns[p].status = "recovering", e.x = ns[p].nonce, e.v >= ns[p].view
  PROVE  Goes(ns, nt, com, p, Step(ns[p], e))
<1>. DEFINE s == ns[p]
            from == s.recFrom \cup {e.j}
            later == e.v > s.recView
            fromPrimary == e.v >= s.recView /\ e.k # NoCommit
            w == IF later THEN e.v ELSE s.recView
            l == IF fromPrimary THEN e.l ELSE IF later THEN <<>> ELSE s.recLog
            k == IF fromPrimary THEN e.k ELSE IF later THEN NoCommit ELSE s.recCommit
            z == Settled(s)
            g == [z EXCEPT !.status = "normal", !.view = w, !.log = l, !.commit = k,
                           !.lastNormal = w]
            h == [s EXCEPT !.recFrom = from, !.recView = w, !.recLog = l, !.recCommit = k]
<1>1. Step(s, e) = IF Cardinality(from) >= F + 1 /\ w # NoView /\ k # NoCommit
                   THEN Quiet(g) ELSE Quiet(h)
  BY DEF Step
<1>2. /\ ns \in [Replica -> Node] /\ s \in Node /\ s.me = p /\ ReplicaOk(L, B, nt, p, s)
      /\ s.view \in Nat /\ s.view \in View /\ nt \subseteq Message
  BY HoldsTypes
<1>3. /\ s.recFrom \in SUBSET Replica /\ s.recView \in OptView /\ s.recLog \in Log
      /\ s.recCommit \in OptCommit /\ s.recView \in Int
  BY <1>2, NodeTypes, Numbers
<1>4. /\ e \in Message /\ e.v \in View /\ e.v \in Nat /\ e.l \in Log /\ e.k \in OptCommit
      /\ e.j \in Replica /\ MessageOk(L, B, ns, nt, e)
  BY <1>2, MessageTypes, Numbers DEF Holds, MessagesInv
<1>5. e.k # NoCommit => RestoresOk(L, B, nt, p, e.l, e.k, e.v)
  BY <1>4 DEF MessageOk, RestoresOk
<1>6. /\ s.log = <<>> /\ s.commit = 0
      /\ s.recCommit # NoCommit =>
           s.recView >= s.view /\ RestoresOk(L, B, nt, p, s.recLog, s.recCommit, s.recView)
  BY <1>2 DEF ReplicaOk, RecoveringOk
<1>7. /\ from \in SUBSET Replica /\ w \in OptView /\ l \in Log /\ k \in OptCommit
  <2>1. <<>> \in Log /\ NoCommit \in OptCommit /\ e.v \in OptView
    BY <1>4, LogIs, Constants DEF OptCommit, OptView
  <2>. QED  BY <1>3, <1>4, <2>1
<1>8. k # NoCommit => w >= s.view /\ RestoresOk(L, B, nt, p, l, k, w)
  <2>1. CASE fromPrimary
    <3>1. w = e.v /\ l = e.l /\ k = e.k
      BY <1>3, <1>4, <2>1
    <3>. HIDE DEF w, l, k
    <3>. QED  BY <1>5, <2>1, <3>1
  <2>2. CASE ~ fromPrimary /\ ~ later
    <3>1. w = s.recView /\ l = s.recLog /\ k = s.recCommit
      BY <2>2
    <3>. HIDE DEF w, l, k
    <3>. QED  BY <1>6, <3>1
  <2>3. CASE ~ fromPrimary /\ later
    BY <2>3
  <2>. QED  BY <2>1, <2>2, <2>3
<1>. HIDE DEF from, w, l, k
<1>9. CASE Cardinality(from) >= F + 1 /\ w # NoView /\ k # NoCommit
  <2>1. /\ RestoresOk(L, B, nt, p, l, k, w) /\ w >= s.view /\ w \in View /\ w \in Nat
        /\ k \in OpNum
    BY <1>7, <1>8, <1>9, Numbers
  <2>2. z \in Node /\ z.me = p /\ z.nonce = s.nonce
    BY <1>2, SettledIs
  <2>. HIDE DEF z
  <2>3. /\ g \in Node /\ g.me = p /\ g.nonce = s.nonce /\ g.status = "normal" /\ g.view = w
        /\ g.log = l /\ g.commit = k /\ g.lastNormal = w
    BY <1>7, <2>1, <2>2 DEF Node, Status
  <2>. HIDE DEF g
  <2>4. ASSUME NEW n \in 1..MaxLog, Accepted(L, B, nt, p, n, w) PROVE n <= Len(l)
    <3>1. PICK x \in n..MaxLog : Ok(p, w, x) \in nt
      BY <2>1, <2>4 DEF Accepted, RestoresOk
    <3>2. x \in 1..MaxLog /\ x \in Nat /\ n \in Nat
      BY Constants
    <3>3. x <= Len(l)
      BY <2>1, <3>1, <3>2 DEF RestoresOk
    <3>. QED  BY <1>7, <3>2, <3>3, LogTypes
  <2>. HIDE DEF Holds
  <2>5. Holds(L, B, [ns EXCEPT ![p] = g], nt, com)
    BY <2>1, <2>3, <2>4, LogTaken DEF RestoresOk
  <2>. QED  BY <1>1, <1>9, <2>5, GoesQuiet
<1>10. CASE ~ (Cardinality(from) >= F + 1 /\ w # NoView /\ k # NoCommit)
  <2>1. /\ h \in Node /\ h.me = p /\ h.nonce = s.nonce /\ h.status = "recovering"
        /\ h.view = s.view /\ h.log = <<>> /\ h.commit = 0 /\ h.recView = w /\ h.recLog = l
        /\ h.recCommit = k
    BY <1>2, <1>6, <1>7 DEF Node
  <2>. HIDE DEF h, Holds
  <2>2. Holds(L, B, [ns EXCEPT ![p] = h], nt, com)
    BY <1>8, <2>1, CrashMoves
  <2>. QED  BY <1>1, <1>10, <2>2, GoesQuiet
<1>. QED  BY <1>9, <1>10
=============================================================================
