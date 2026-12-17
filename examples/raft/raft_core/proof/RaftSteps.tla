----------------------------- MODULE RaftSteps ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Parts that the events of Step share: a server takes a higher term, a    *)
(* leader advances its commitIndex and sends AppendEntries, and a step     *)
(* ends by adding what it committed and applied to the histories.          *)
(***************************************************************************)
EXTENDS RaftCommits

\* What server p's step from node s to result r makes of the histories.
Elected(p, s, r, el) ==
  IF r.node.state = "Leader" /\ s.state # "Leader" THEN el \cup {<<r.node.currentTerm, p>>}
  ELSE el
Inherited(s, r, inh) ==
  IF r.node.state = "Leader" /\ s.state # "Leader" THEN inh \cup Inherits(r.node) ELSE inh

\* The state after p's step to result r, with the table of leaders' logs M.
Ends(M, ns, nt, el, inh, com, ap, p, r) ==
  Holds(M, [ns EXCEPT ![p] = r.node], nt \cup Range(r.out), Elected(p, ns[p], r, el),
        Inherited(ns[p], r, inh), com \cup NewlyCommitted(r.node, nt, r.out),
        ap \cup NewlyApplied(ns[p], r.node))

LEMMA OverwriteTwice ==
  ASSUME NEW ns \in [Server -> Node], NEW p \in Server, NEW g, NEW n
  PROVE  /\ [[ns EXCEPT ![p] = g] EXCEPT ![p] = n] = [ns EXCEPT ![p] = n]
         /\ [ns EXCEPT ![p] = g][p] = g
OBVIOUS

LEMMA RangeIs ==
  Range(<<>>) = {} /\ \A x : Range(<<x>>) = {x}
BY DEF Range

\* A follower that keeps its log.
LEMMA FollowerOk ==
  ASSUME NEW L, NEW nt, NEW el, NEW p, NEW s \in Node, ServerOk(L, nt, el, p, s),
         NEW n \in Node, n.me = s.me, n.log = s.log, n.currentTerm >= s.currentTerm,
         n.state = "Follower"
  PROVE  ServerOk(L, nt, el, p, n)
<1>1. /\ s.currentTerm \in Nat /\ n.currentTerm \in Nat
      /\ \A i \in 1..Len(s.log) : s.log[i].term \in Nat
  BY NodeTypes, TermNat, EntryIs
<1>. QED  BY <1>1 DEF ServerOk

LEMMA FollowIs ==
  ASSUME NEW s \in Node
  PROVE  /\ Follow(s) \in Node /\ Follow(s).me = s.me /\ Follow(s).log = s.log
         /\ Follow(s).currentTerm = s.currentTerm /\ Follow(s).votedFor = s.votedFor
         /\ Follow(s).commitIndex = s.commitIndex /\ Follow(s).state = "Follower"
BY Constants DEF Follow, Node, Role, Index

LEMMA UpdateIs ==
  ASSUME NEW s \in Node, NEW t \in Term, NEW u, u = UpdateTerm(s, t)
  PROVE  /\ u \in Node /\ u.me = s.me /\ u.log = s.log /\ u.commitIndex = s.commitIndex
         /\ u.currentTerm >= s.currentTerm /\ u.currentTerm >= t
         /\ u.currentTerm = s.currentTerm => u = s
         /\ u # s => u.state = "Follower" /\ u.currentTerm = t
<1>1. s.currentTerm \in Nat /\ t \in Nat /\ t \in Term
  BY NodeTypes, TermNat
<1>2. CASE t > s.currentTerm
  <2>1. u = [Follow(s) EXCEPT !.currentTerm = t, !.votedFor = Nil]
    BY <1>2 DEF UpdateTerm
  <2>2. /\ u \in Node /\ u.me = Follow(s).me /\ u.log = Follow(s).log
        /\ u.commitIndex = Follow(s).commitIndex /\ u.state = Follow(s).state
        /\ u.currentTerm = t
    BY <2>1, FollowIs DEF Node, OptServer
  <2>. QED  BY <1>1, <1>2, <2>2, FollowIs
<1>3. CASE ~ (t > s.currentTerm)
  BY <1>1, <1>3 DEF UpdateTerm
<1>. QED  BY <1>2, <1>3

\* Every event but a local one starts by taking a higher term.
LEMMA TermTaken ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap),
         NEW p \in Server, NEW t \in Term, NEW u, u = UpdateTerm(ns[p], t)
  PROVE  Holds(L, [ns EXCEPT ![p] = u], nt, el, inh, com, ap)
<1>1. ns \in [Server -> Node] /\ ns[p] \in Node /\ ServerOk(L, nt, el, p, ns[p])
  BY HoldsTypes
<1>2. CASE u = ns[p]
  BY <1>1, <1>2
<1>3. CASE u # ns[p]
  <2>1. /\ u \in Node /\ u.me = ns[p].me /\ u.log = ns[p].log
        /\ u.commitIndex = ns[p].commitIndex /\ u.currentTerm >= ns[p].currentTerm
        /\ u.currentTerm # ns[p].currentTerm /\ u.state = "Follower"
    BY <1>1, <1>3, UpdateIs
  <2>2. ServerOk(L, nt, el, p, u)
    BY <1>1, <2>1, FollowerOk
  <2>3. /\ ns[p].currentTerm \in Nat /\ u.currentTerm \in Nat
        /\ \A i \in 1..u.commitIndex : CommittedAt(com, u.log, i, ns[p].currentTerm)
    BY <1>1, <2>1, NodeTypes, TermNat DEF Holds, IndexInv
  <2>4. \A i \in 1..u.commitIndex : CommittedAt(com, u.log, i, u.currentTerm)
    BY <2>1, <2>3, TermNat DEF CommittedAt
  <2>. QED  BY <2>1, <2>2, <2>4, ServerMoves
<1>. QED  BY <1>2, <1>3

-----------------------------------------------------------------------------
(***************************************************************************)
(* The end of a step: server p, already at the log and term of its last    *)
(* node n, commits, goes to n, sends the messages O and applies. mt holds  *)
(* the network before the step, nt, and the acknowledgements of the step.  *)
(***************************************************************************)
LEMMA StepEnds ==
  ASSUME NEW L, NEW ms, NEW nt, NEW mt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ms, mt, el, inh, com, ap),
         NEW p \in Server, NEW n \in Node, NEW s \in Node, NEW out, NEW O, NEW cm,
         cm = com \cup NewlyCommitted(n, nt, out),
         n.log = ms[p].log, n.currentTerm = ms[p].currentTerm, n.votedFor = ms[p].votedFor,
         n.state = "Candidate" => ms[p].state = "Candidate",
         ServerOk(L, mt, el, p, n),
         nt \subseteq mt,
         \A l, q \in Server, k \in Index, j \in 1..Len(out) :
           out[j] = Ack(l, q, n.currentTerm, k) => Ack(l, q, n.currentTerm, k) \in mt,
         \A i \in 1..n.commitIndex : CommittedAt(cm, n.log, i, n.currentTerm),
         \A m \in O : Harmless(L, [ms EXCEPT ![p] = n], el, cm, m)
  PROVE  Holds(L, [ms EXCEPT ![p] = n], mt \cup O, el, inh, cm, ap \cup NewlyApplied(s, n))
<1>. DEFINE xs == [ms EXCEPT ![p] = n]
<1>0. ms \in [Server -> Node] /\ xs[p] = n /\ ms[p].currentTerm \in Nat
  BY HoldsTypes
<1>1. Holds(L, ms, mt, el, inh, cm, ap)
  <2>1. \A l, q \in Server, k \in Index :
          (\/ Ack(l, q, n.currentTerm, k) \in nt
           \/ \E j \in 1..Len(out) : out[j] = Ack(l, q, n.currentTerm, k))
            => Ack(l, q, n.currentTerm, k) \in mt
    OBVIOUS
  <2>2. Holds(L, ms, mt, el, inh, com \cup NewlyCommitted(n, nt, out), ap)
    BY <2>1, EntriesCommitted
  <2>. QED  BY <2>2
<1>2. Holds(L, xs, mt, el, inh, cm, ap)
  <2>1. n.currentTerm >= ms[p].currentTerm
    BY <1>0
  <2>. QED  BY <1>1, <2>1, ServerMoves
<1>. HIDE DEF xs
<1>3. Holds(L, xs, mt \cup O, el, inh, cm, ap)
  BY <1>2, MessagesSent DEF xs
<1>4. Holds(L, xs, mt \cup O, el, inh, cm, ap \cup NewlyApplied(s, xs[p]))
  BY <1>3, EntriesApplied
<1>. QED  BY <1>0, <1>4 DEF xs

\* The same of a step that changes no more than the messages sent.
LEMMA QuietEnds ==
  ASSUME NEW L, NEW ms, NEW nt, NEW mt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ms, mt, el, inh, com, ap),
         NEW p \in Server, NEW s \in Node, NEW out, NEW O,
         nt \subseteq mt,
         \A l, q \in Server, k \in Index, j \in 1..Len(out) :
           out[j] = Ack(l, q, ms[p].currentTerm, k) => Ack(l, q, ms[p].currentTerm, k) \in mt,
         \A m \in O : Harmless(L, ms, el, com \cup NewlyCommitted(ms[p], nt, out), m)
  PROVE  Holds(L, ms, mt \cup O, el, inh, com \cup NewlyCommitted(ms[p], nt, out),
               ap \cup NewlyApplied(s, ms[p]))
<1>. DEFINE n == ms[p]
            cm == com \cup NewlyCommitted(n, nt, out)
<1>1. ms \in [Server -> Node] /\ n \in Node /\ ServerOk(L, mt, el, p, n)
  BY HoldsTypes
<1>2. [ms EXCEPT ![p] = n] = ms
  BY <1>1
<1>3. \A i \in 1..n.commitIndex : CommittedAt(cm, n.log, i, n.currentTerm)
  BY DEF Holds, IndexInv, CommittedAt
<1>e. cm = com \cup NewlyCommitted(n, nt, out) /\ n = ms[p]
  OBVIOUS
<1>. HIDE DEF n, cm
<1>4. Holds(L, [ms EXCEPT ![p] = n], mt \cup O, el, inh, cm, ap \cup NewlyApplied(s, n))
  <2>1. \A m \in O : Harmless(L, [ms EXCEPT ![p] = n], el, cm, m)
    BY <1>2, <1>e
  <2>2. \A l, q \in Server, k \in Index, j \in 1..Len(out) :
          out[j] = Ack(l, q, n.currentTerm, k) => Ack(l, q, n.currentTerm, k) \in mt
    BY <1>e
  <2>. QED  BY <1>1, <1>3, <1>e, <2>1, <2>2, StepEnds
<1>. QED  BY <1>2, <1>4 DEF n, cm

-----------------------------------------------------------------------------
(***************************************************************************)
(* A leader advances its commitIndex, or not, and sends AppendEntries.     *)
(***************************************************************************)
LEMMA OtherType ==
  ASSUME NEW p \in Server, NEW i \in 1..(N - 1)
  PROVE  Other(p, i) \in Server
BY Constants DEF Server, Other

LEMMA AdvanceIs ==
  ASSUME NEW s \in Node, NEW b, b = AdvanceCommit(s)
  PROVE  /\ b \in Node /\ b.me = s.me /\ b.log = s.log /\ b.currentTerm = s.currentTerm
         /\ b.votedFor = s.votedFor /\ b.state = s.state /\ b.votesGranted = s.votesGranted
         /\ b.nextIndex = s.nextIndex /\ b.matchIndex = s.matchIndex
         /\ b.commitIndex = s.commitIndex \/ CanCommit(s, b.commitIndex)
<1>1. CASE \E i \in Index : CanCommit(s, i)
  <2>. DEFINE P(i) == CanCommit(s, i) /\ \A j \in Index : CanCommit(s, j) => j <= i
              c == CHOOSE i \in Index : P(i)
  <2>1. \E i \in Index : P(i)
    <3>. DEFINE R(m) == (\E i \in Index : CanCommit(s, i) /\ i >= MaxLog - m)
                          => \E i \in Index : P(i)
    <3>1. R(0)
      BY Constants DEF Index
    <3>2. ASSUME NEW m \in Nat, R(m) PROVE R(m + 1)
      <4>1. CASE \E i \in Index : CanCommit(s, i) /\ i >= MaxLog - m
        BY <3>2, <4>1
      <4>2. CASE ~ \E i \in Index : CanCommit(s, i) /\ i >= MaxLog - m
        <5>. SUFFICES ASSUME NEW i \in Index, CanCommit(s, i), i >= MaxLog - (m + 1)
                      PROVE  P(i)
          OBVIOUS
        <5>1. \A j \in Index : CanCommit(s, j) => j < MaxLog - m
          BY <4>2, Constants DEF Index
        <5>. QED  BY <5>1, Constants DEF Index
      <4>. QED  BY <4>1, <4>2
    <3>. HIDE DEF R
    <3>3. \A m \in Nat : R(m)
      BY <3>1, <3>2, NatInduction, Isa
    <3>4. R(MaxLog)
      BY <3>3, Constants
    <3>. QED  BY <1>1, <3>4, Constants DEF R, Index
  <2>2. c \in Index /\ CanCommit(s, c)
    BY <2>1
  <2>3. b = [s EXCEPT !.commitIndex = c]
    BY <1>1 DEF AdvanceCommit
  <2>. HIDE DEF c
  <2>. QED  BY <2>2, <2>3 DEF Node
<1>2. CASE ~ \E i \in Index : CanCommit(s, i)
  BY <1>2 DEF AdvanceCommit
<1>. QED  BY <1>1, <1>2

LEMMA LeaderEnds ==
  ASSUME NEW L, NEW ms, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ms, nt, el, inh, com, ap),
         NEW p \in Server, NEW s \in Node, ms[p].state = "Leader",
         NEW b, b = ms[p] \/ b = AdvanceCommit(ms[p]), NEW r, r = Lead(b)
  PROVE  /\ r.node = b /\ b.state = "Leader"
         /\ b.currentTerm = ms[p].currentTerm /\ b.log = ms[p].log
         /\ Holds(L, [ms EXCEPT ![p] = r.node], nt \cup Range(r.out), el, inh,
                  com \cup NewlyCommitted(r.node, nt, r.out), ap \cup NewlyApplied(s, r.node))
<1>. DEFINE g == ms[p]
            v == g.currentTerm
            out == [i \in 1..(N - 1) |-> AppendEntries(b, Other(b.me, i))]
            cm == com \cup NewlyCommitted(b, nt, out)
<1>1. /\ g \in Node /\ ServerOk(L, nt, el, p, g) /\ g.me = p /\ v \in Term /\ v \in Nat
      /\ L \in [Term -> Seq(Entry)] /\ nt \subseteq Message
      /\ \A i \in 1..g.commitIndex : CommittedAt(com, g.log, i, v)
  BY HoldsTypes DEF Holds, IndexInv
<1>2. /\ b \in Node /\ b.me = p /\ b.log = g.log /\ b.currentTerm = v
      /\ b.votedFor = g.votedFor /\ b.state = "Leader" /\ b.matchIndex = g.matchIndex
      /\ b.commitIndex = g.commitIndex \/ CanCommit(g, b.commitIndex)
  BY <1>1, AdvanceIs
<1>3. r.node = b /\ r.out = out
  BY <1>2 DEF Lead
<1>4. /\ <<v, p>> \in el /\ b.log = L[v] /\ ServerOk(L, nt, el, p, b)
      /\ b.log \in Seq(Entry) /\ Len(b.log) \in Nat /\ Len(b.log) <= MaxLog
      /\ b.commitIndex \in Nat /\ b.nextIndex \in [Server -> 1..(MaxLog + 1)]
  BY <1>1, <1>2, NodeTypes, TermNat DEF ServerOk
<1>5. \A i \in 1..b.commitIndex : CommittedAt(cm, b.log, i, v)
  <2>1. CASE b.commitIndex = g.commitIndex
    BY <1>1, <1>2, <2>1 DEF CommittedAt
  <2>2. CASE CanCommit(g, b.commitIndex)
    <3>. DEFINE c == b.commitIndex
                A == {q \in Server : g.matchIndex[q] >= c}
    <3>1. /\ c <= Len(b.log) /\ b.log[c].term = v /\ IsMajority({p} \cup A) /\ c >= 1
      BY <1>1, <1>2, <1>4, <2>2, NodeTypes, TermNat DEF CanCommit
    <3>2. A \subseteq Acknowledged(nt, out, p, v, c)
      <4>. SUFFICES ASSUME NEW q \in Server, g.matchIndex[q] >= c
                    PROVE  \E k \in c..MaxLog : Ack(p, q, v, k) \in nt
        BY DEF Acknowledged
      <4>1. g.matchIndex[q] \in Nat /\ g.matchIndex[q] <= MaxLog
        BY <1>1, NodeTypes, TermNat
      <4>2. Ack(p, q, v, g.matchIndex[q]) \in nt
        BY <1>1, <1>4, <3>1, <4>1 DEF ServerOk
      <4>. QED  BY <1>4, <4>1, <4>2, Constants
    <3>3. IsMajority({p} \cup Acknowledged(nt, out, p, v, c))
      <4>1. {p} \cup Acknowledged(nt, out, p, v, c) \in SUBSET Server
        BY DEF Acknowledged
      <4>. QED  BY <3>1, <3>2, <4>1, QuorumGrows DEF Quorum
    <3>4. Replicated(b, nt, out, c)
      BY <1>2, <3>1, <3>3 DEF Replicated
    <3>5. ASSUME NEW i \in 1..c PROVE CommittedAt(cm, b.log, i, v)
      <4>1. i \in 1..Len(b.log) /\ c \in i..Len(b.log)
        BY <1>4, <3>1
      <4>2. <<i, v, b.log[i].term, b.log[i].val>> \in NewlyCommitted(b, nt, out)
        BY <1>2, <3>4, <4>1 DEF NewlyCommitted
      <4>. QED  BY <1>1, <4>1, <4>2 DEF CommittedAt
    <3>. QED  BY <3>5
  <2>. QED  BY <1>2, <2>1, <2>2
<1>6. ASSUME NEW i \in 1..(N - 1)
      PROVE  Harmless(L, [ms EXCEPT ![p] = b], el, cm, out[i])
  <2>. DEFINE q == Other(p, i)
              prev == b.nextIndex[q] - 1
              last == IF prev < Len(b.log) THEN prev + 1 ELSE prev
              m == AppendEntries(b, q)
  <2>1. q \in Server /\ prev \in Nat /\ prev <= MaxLog /\ prev \in Index
    BY <1>4, OtherType, Constants DEF Index
  <2>2. out[i] = m
    BY <1>2
  <2>3. /\ m.tag = "AppendEntries" /\ m.to = q /\ m.term = v /\ m.leaderId = p
        /\ m.prevLogIndex = prev
        /\ m.prevLogTerm = IF prev >= 1 /\ prev <= Len(b.log) THEN b.log[prev].term ELSE 0
        /\ m.entries = IF prev < Len(b.log) THEN <<b.log[prev + 1]>> ELSE <<>>
        /\ m.leaderCommit = IF b.commitIndex < last THEN b.commitIndex ELSE last
    BY <1>2 DEF AppendEntries
  <2>4. /\ m.prevLogTerm \in Term /\ m.entries \in BSeq(Entry, 1) /\ m.leaderCommit \in Index
        /\ m.leaderCommit <= b.commitIndex
    <3>1. m.prevLogTerm \in Term
      BY <1>4, <2>1, <2>3, EntryIs, Constants DEF Term
    <3>2. m.entries \in BSeq(Entry, 1)
      <4>1. prev < Len(b.log) => b.log[prev + 1] \in Entry
        BY <1>4, <2>1
      <4>. QED  BY <2>3, <4>1, BSeqIs
    <3>3. m.leaderCommit \in Index /\ m.leaderCommit <= b.commitIndex
      <4>1. b.commitIndex \in Index /\ last \in Nat /\ last <= MaxLog
        <5>1. b.commitIndex \in Index
          BY <1>2, NodeTypes
        <5>2. CASE prev < Len(b.log)
          BY <1>4, <2>1, <5>1, <5>2, Constants
        <5>3. CASE ~ (prev < Len(b.log))
          BY <2>1, <5>1, <5>3
        <5>. QED  BY <5>2, <5>3
      <4>. QED  BY <1>4, <2>3, <4>1, Constants DEF Index
    <3>. QED  BY <3>1, <3>2, <3>3
  <2>5. m \in Message
    BY <1>1, <1>2, <2>1, <2>3, <2>4 DEF Message, AppendEntries
  <2>6. AppendOk(L, el, cm, m)
    <3>1. \/ prev = 0 \/ m.prevLogTerm = 0 \/ Has(L[v], prev, m.prevLogTerm)
      BY <1>4, <2>1, <2>3 DEF Has
    <3>2. m.entries # <<>> => prev + 1 <= Len(L[v]) /\ m.entries[1] = L[v][prev + 1]
      BY <1>4, <2>1, <2>3
    <3>3. \A j \in 1..m.leaderCommit : CommittedAt(cm, L[v], j, v)
      BY <1>4, <1>5, <2>4, TermNat
    <3>. QED  BY <1>4, <2>3, <3>1, <3>2, <3>3 DEF AppendOk
  <2>. HIDE DEF m
  <2>. QED  BY <2>2, <2>3, <2>5, <2>6 DEF Harmless, GrantMsg, Ack
<1>7. \A l, q \in Server, k \in Index, j \in 1..Len(out) : out[j] # Ack(l, q, v, k)
  <2>1. Len(out) = N - 1
    BY Constants
  <2>. QED  BY <1>6, <2>1 DEF Harmless
<1>8. \A m \in Range(out) : Harmless(L, [ms EXCEPT ![p] = b], el, cm, m)
  BY <1>6 DEF Range
<1>e. cm = com \cup NewlyCommitted(b, nt, out)
  OBVIOUS
<1>. HIDE DEF out, cm
<1>9. Holds(L, [ms EXCEPT ![p] = b], nt \cup Range(out), el, inh, cm, ap \cup NewlyApplied(s, b))
  <2>1. \A l, q \in Server, k \in Index, j \in 1..Len(out) :
          out[j] = Ack(l, q, b.currentTerm, k) => Ack(l, q, b.currentTerm, k) \in nt
    BY <1>2, <1>7
  <2>2. \A i \in 1..b.commitIndex : CommittedAt(cm, b.log, i, b.currentTerm)
    BY <1>2, <1>5
  <2>3. /\ b \in Node /\ b.log = ms[p].log /\ b.currentTerm = ms[p].currentTerm
        /\ b.votedFor = ms[p].votedFor /\ b.state # "Candidate" /\ ServerOk(L, nt, el, p, b)
    BY <1>2, <1>4
  <2>. HIDE DEF g, v
  <2>. QED  BY <1>8, <1>e, <2>1, <2>2, <2>3, StepEnds
<1>. QED  BY <1>2, <1>3, <1>9 DEF cm
=============================================================================
