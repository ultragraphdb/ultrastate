---------------------------- MODULE RaftAppends -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The last two events of Step keep the invariant: entries arrive, and     *)
(* their acknowledgement.                                                  *)
(***************************************************************************)
EXTENDS RaftCommands

LEMMA AppendGoes ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap), NEW p \in Server, NEW e \in nt,
         e.tag = "AppendEntries", NEW r, r = Step(ns[p], e)
  PROVE  Goes(ns, nt, el, inh, com, ap, p, r)
<1>. DEFINE s == ns[p]
            u == UpdateTerm(s, e.term)
            f == Follow(u)
            last == e.prevLogIndex + Len(e.entries)
            ci == IF e.leaderCommit < last
                  THEN IF e.leaderCommit > f.commitIndex THEN e.leaderCommit ELSE f.commitIndex
                  ELSE IF last > f.commitIndex THEN last ELSE f.commitIndex
            h == [f EXCEPT !.log = Merge(f.log, e.prevLogIndex, e.entries)]
            g == [f EXCEPT !.log = Merge(f.log, e.prevLogIndex, e.entries), !.commitIndex = ci]
            z == [f EXCEPT !.log = Merge(f.log, e.prevLogIndex, e.entries),
                           !.commitIndex = IF e.leaderCommit < last
                                           THEN IF e.leaderCommit > @ THEN e.leaderCommit ELSE @
                                           ELSE IF last > @ THEN last ELSE @]
<1>0. /\ ns \in [Server -> Node] /\ s \in Node /\ s.me = p /\ e \in Message
      /\ e.term \in Term /\ e.leaderId \in Server /\ L \in [Term -> Seq(Entry)]
      /\ e.prevLogIndex \in Nat /\ e.entries \in Seq(Entry) /\ Len(e.entries) \in 0..1
      /\ e.leaderCommit \in Index /\ AppendOk(L, el, com, e)
  BY HoldsTypes, MessageTypes, TermNat DEF Holds, AppendsInv
<1>1. r = IF e.term < u.currentTerm
          THEN Send(u, AppendEntriesResponse(u, e.leaderId, FALSE, 0))
          ELSE IF u.state = "Leader" THEN Quiet(u)
          ELSE IF ~ Matches(f.log, e.prevLogIndex, e.prevLogTerm, e.entries)
          THEN Send(f, AppendEntriesResponse(f, e.leaderId, FALSE, 0))
          ELSE Send(z, AppendEntriesResponse(z, e.leaderId, TRUE, last))
  BY DEF Step
<1>2. /\ u \in Node /\ u.me = p /\ u.currentTerm \in Term /\ u.currentTerm \in Nat
      /\ u.currentTerm >= e.term
      /\ u.state = "Leader" => s.state = "Leader"
  BY <1>0, UpdateIs, NodeTypes, TermNat
<1>3. Holds(L, [ns EXCEPT ![p] = u], nt, el, inh, com, ap)
  BY <1>0, TermTaken
<1>. HIDE DEF u
<1>4. /\ f \in Node /\ f.me = p /\ f.log = u.log /\ f.currentTerm = u.currentTerm
      /\ f.votedFor = u.votedFor /\ f.commitIndex = u.commitIndex /\ f.state = "Follower"
  BY <1>2, FollowIs
<1>. HIDE DEF f
<1>z. z = g
  BY <1>4 DEF Node
<1>. HIDE DEF z
<1>5. Holds(L, [ns EXCEPT ![p] = f], nt, el, inh, com, ap)
  <2>. DEFINE ms == [ns EXCEPT ![p] = u]
  <2>1. ms[p] = u /\ [ms EXCEPT ![p] = f] = [ns EXCEPT ![p] = f]
    BY <1>0, OverwriteTwice
  <2>. HIDE DEF ms
  <2>2. Holds(L, ms, nt, el, inh, com, ap)
    BY <1>3 DEF ms
  <2>3. ServerOk(L, nt, el, p, u) /\ f.currentTerm >= u.currentTerm
    BY <1>2, <1>4, <2>1, <2>2, HoldsTypes
  <2>4. ServerOk(L, nt, el, p, f)
    BY <1>2, <1>4, <2>3, FollowerOk
  <2>5. \A i \in 1..f.commitIndex : CommittedAt(com, f.log, i, f.currentTerm)
    BY <1>4, <2>1, <2>2 DEF Holds, IndexInv
  <2>. QED  BY <1>4, <2>1, <2>2, <2>3, <2>4, <2>5, ServerMoves
<1>6. \A x \in {u, f} : Refuses(p, u.currentTerm, AppendEntriesResponse(x, e.leaderId, FALSE, 0))
  BY <1>0, <1>2, <1>4, Constants DEF Refuses, AppendEntriesResponse, Message, Index
<1>7. CASE e.term < u.currentTerm
  BY <1>0, <1>1, <1>2, <1>3, <1>6, <1>7, RefusalGoes
<1>8. CASE ~ (e.term < u.currentTerm) /\ u.state = "Leader"
  BY <1>0, <1>1, <1>2, <1>3, <1>8, RefusalGoes
<1>9. CASE /\ ~ (e.term < u.currentTerm) /\ u.state # "Leader"
           /\ ~ Matches(f.log, e.prevLogIndex, e.prevLogTerm, e.entries)
  <2>1. r = Send(f, AppendEntriesResponse(f, e.leaderId, FALSE, 0)) /\ f.state # "Leader"
    BY <1>1, <1>4, <1>9
  <2>. QED  BY <1>0, <1>5, <1>6, <2>1, RefusalGoes
<1>10. CASE /\ ~ (e.term < u.currentTerm) /\ u.state # "Leader"
            /\ Matches(f.log, e.prevLogIndex, e.prevLogTerm, e.entries)
  <2>. DEFINE ms == [ns EXCEPT ![p] = f]
              v == e.term
              ys == [ns EXCEPT ![p] = h]
              a == Ack(e.leaderId, p, v, last)
              mt == nt \cup {a}
  <2>1. v = f.currentTerm /\ v \in Nat
    BY <1>0, <1>2, <1>4, <1>10, TermNat
  <2>2. Merge(f.log, e.prevLogIndex, e.entries) \in BSeq(Entry, MaxLog)
    <3>1. f.log \in Seq(Entry) /\ Len(f.log) \in Nat /\ Len(f.log) <= MaxLog
      BY <1>4, NodeTypes
    <3>2. CASE e.entries = <<>> \/ (/\ e.prevLogIndex < Len(f.log)
                                    /\ f.log[e.prevLogIndex + 1].term = e.entries[1].term)
      BY <1>4, <3>2 DEF Merge, Node
    <3>3. CASE ~ (e.entries = <<>> \/ (/\ e.prevLogIndex < Len(f.log)
                                       /\ f.log[e.prevLogIndex + 1].term = e.entries[1].term))
      <4>. DEFINE z == [j \in 1..e.prevLogIndex |-> f.log[j]]
      <4>1. /\ Len(e.entries) = 1 /\ e.entries[1] \in Entry
            /\ e.prevLogIndex <= Len(f.log) /\ e.prevLogIndex + 1 <= MaxLog
        BY <1>0, <1>10, <3>1, <3>3 DEF Matches
      <4>2. z \in Seq(Entry) /\ Len(z) = e.prevLogIndex
        BY <1>0, <3>1, <4>1
      <4>3. Merge(f.log, e.prevLogIndex, e.entries) = Append(z, e.entries[1])
        BY <3>3 DEF Merge
      <4>. HIDE DEF z
      <4>4. Append(z, e.entries[1]) \in Seq(Entry) /\ Len(Append(z, e.entries[1])) <= MaxLog
        BY <4>1, <4>2
      <4>. QED  BY <4>3, <4>4, BSeqIs, Constants
    <3>. QED  BY <3>2, <3>3
  <2>3. /\ h \in Node /\ h.me = p /\ h.log = Merge(f.log, e.prevLogIndex, e.entries)
        /\ h.currentTerm = v /\ h.votedFor = f.votedFor /\ h.commitIndex = f.commitIndex
        /\ h.state = "Follower"
    BY <1>4, <2>1, <2>2 DEF Node
  <2>. HIDE DEF h
  <2>4. /\ Holds(L, ys, nt, el, inh, com, ap) /\ ys[p] = h
        /\ last \in Index /\ last <= Len(h.log) /\ last <= Len(L[v])
        /\ \A j \in 1..last : h.log[j] = L[v][j]
    <3>1. ms[p] = f /\ [ms EXCEPT ![p] = h] = ys /\ ys[p] = h
      BY <1>0, OverwriteTwice
    <3>. HIDE DEF ms, ys
    <3>2. Holds(L, ms, nt, el, inh, com, ap)
      BY <1>5 DEF ms
    <3>3. Writes(ms[p], e, h)
      BY <1>4, <2>1, <2>3, <3>1 DEF Writes
    <3>. HIDE DEF last
    <3>4. /\ Holds(L, [ms EXCEPT ![p] = h], nt, el, inh, com, ap)
          /\ last \in Index /\ last <= Len(h.log) /\ last <= Len(L[v])
          /\ \A j \in 1..last : h.log[j] = L[v][j]
      <4>1. last = e.prevLogIndex + Len(e.entries)
        BY DEF last
      <4>2. /\ e.term = ms[p].currentTerm /\ ms[p].state = "Follower"
            /\ Matches(ms[p].log, e.prevLogIndex, e.prevLogTerm, e.entries)
        BY <1>4, <1>10, <2>1, <3>1
      <4>. QED  BY <3>2, <3>3, <4>1, <4>2, EntriesWritten
    <3>. QED  BY <3>1, <3>4
  <2>. HIDE DEF ys, last
  <2>5. Holds(L, ys, mt, el, inh, com, ap)
    BY <1>0, <2>3, <2>4, IndexAcked DEF AppendOk
  <2>6. /\ ci \in Index /\ \A i \in 1..ci : CommittedAt(com, h.log, i, v)
    <3>1. /\ f.commitIndex \in Index /\ f.commitIndex \in Nat /\ last \in Nat
          /\ e.leaderCommit \in Nat
      BY <1>0, <1>4, <2>4, NodeTypes, TermNat
    <3>2. \A i \in 1..f.commitIndex : CommittedAt(com, h.log, i, v)
      BY <2>3, <2>4 DEF Holds, IndexInv
    <3>3. ASSUME NEW i \in 1..e.leaderCommit, i <= last PROVE CommittedAt(com, h.log, i, v)
      <4>1. CommittedAt(com, L[v], i, v)
        BY <1>0 DEF AppendOk
      <4>2. i \in 1..last /\ h.log[i] = L[v][i] /\ i <= Len(h.log)
        <5>1. i \in 1..last
          BY <3>1, <3>3
        <5>2. Len(h.log) \in Nat
          BY <2>3, NodeTypes
        <5>. QED  BY <2>4, <3>1, <5>1, <5>2
      <4>. QED  BY <4>1, <4>2 DEF CommittedAt
    <3>4. CASE ci = f.commitIndex
      BY <3>1, <3>2, <3>4
    <3>5. CASE ci # f.commitIndex
      <4>1. ci \in Index /\ ci <= e.leaderCommit /\ ci <= last
        BY <1>0, <2>4, <3>1, <3>5
      <4>. HIDE DEF ci
      <4>. QED  BY <3>1, <3>3, <4>1, TermNat
    <3>. QED  BY <3>4, <3>5
  <2>7. /\ g \in Node /\ g.me = p /\ g.log = h.log /\ g.currentTerm = v
        /\ g.votedFor = h.votedFor /\ g.commitIndex = ci /\ g.state = "Follower"
    <3>. HIDE DEF ci
    <3>. QED  BY <1>4, <2>1, <2>2, <2>3, <2>6 DEF Node
  <2>8. r = Send(g, AppendEntriesResponse(g, e.leaderId, TRUE, last))
    BY <1>1, <1>10, <1>z
  <2>. HIDE DEF g, ci
  <2>9. r.node = g /\ r.out = <<a>> /\ Range(r.out) = {a}
    <3>1. AppendEntriesResponse(g, e.leaderId, TRUE, last) = a
      BY <2>7 DEF AppendEntriesResponse, Ack
    <3>. HIDE DEF a
    <3>2. r.node = g /\ r.out = <<a>>
      BY <2>8, <3>1 DEF Send
    <3>. QED  BY <3>2, NothingSent
  <2>10. ServerOk(L, mt, el, p, g)
    <3>1. ServerOk(L, mt, el, p, h) /\ v >= v
      BY <2>1, <2>4, <2>5, HoldsTypes
    <3>. QED  BY <2>3, <2>7, <3>1, FollowerOk
  <2>. DEFINE cm == com \cup NewlyCommitted(g, nt, <<a>>)
  <2>11. Holds(L, [ys EXCEPT ![p] = g], mt \cup {}, el, inh, cm, ap \cup NewlyApplied(s, g))
    <3>1. \A l, q \in Server, k \in Index, j \in 1..Len(<<a>>) :
            <<a>>[j] = Ack(l, q, g.currentTerm, k) => Ack(l, q, g.currentTerm, k) \in mt
      OBVIOUS
    <3>2. \A i \in 1..g.commitIndex : CommittedAt(cm, g.log, i, g.currentTerm)
      BY <2>6, <2>7 DEF CommittedAt
    <3>3. nt \subseteq mt
      OBVIOUS
    <3>4. /\ g.log = ys[p].log /\ g.currentTerm = ys[p].currentTerm /\ g.votedFor = ys[p].votedFor
          /\ g.state # "Candidate"
      BY <2>3, <2>4, <2>7
    <3>5. cm = com \cup NewlyCommitted(g, nt, <<a>>)
      OBVIOUS
    <3>6. \A x \in {} : Harmless(L, [ys EXCEPT ![p] = g], el, cm, x)
      OBVIOUS
    <3>. HIDE DEF cm, mt, a
    <3>. QED  BY <1>0, <2>5, <2>7, <2>10, <3>1, <3>2, <3>3, <3>4, <3>5, <3>6, StepEnds
  <2>12. [ys EXCEPT ![p] = g] = [ns EXCEPT ![p] = g] /\ mt \cup {} = nt \cup Range(r.out)
    BY <1>0, <2>9, OverwriteTwice DEF ys
  <2>. QED  BY <1>0, <2>7, <2>9, <2>11, <2>12 DEF Goes, Ends, Elected, Inherited
<1>. QED  BY <1>7, <1>8, <1>9, <1>10

-----------------------------------------------------------------------------
LEMMA AckGoes ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap), NEW p \in Server, NEW e \in nt, e.to = p,
         e.tag = "AppendEntriesResponse", NEW r, r = Step(ns[p], e)
  PROVE  Goes(ns, nt, el, inh, com, ap, p, r)
<1>. DEFINE s == ns[p]
            u == UpdateTerm(s, e.term)
            g == [u EXCEPT !.nextIndex[e.from] = e.matchIndex + 1,
                           !.matchIndex[e.from] = IF e.matchIndex > @ THEN e.matchIndex ELSE @]
            h == [u EXCEPT !.nextIndex[e.from] = IF @ > 1 THEN @ - 1 ELSE 1]
<1>0. /\ ns \in [Server -> Node] /\ s \in Node /\ s.me = p /\ e \in Message
      /\ e.term \in Term /\ e.from \in Server /\ L \in [Term -> Seq(Entry)]
      /\ e.matchIndex \in Index /\ e.matchIndex \in Nat /\ e.matchIndex <= MaxLog
      /\ e.success \in BOOLEAN /\ e.success => e = Ack(p, e.from, e.term, e.matchIndex)
  BY HoldsTypes, MessageTypes, TermNat
<1>1. r = IF u.state = "Leader" /\ e.term = u.currentTerm
          THEN IF e.success THEN Lead(AdvanceCommit(g)) ELSE Lead(h)
          ELSE Quiet(u)
  BY DEF Step
<1>2. /\ u \in Node /\ u.me = p
      /\ u.state # "Follower" => u = s
  BY <1>0, UpdateIs
<1>3. Holds(L, [ns EXCEPT ![p] = u], nt, el, inh, com, ap)
  BY <1>0, TermTaken
<1>. HIDE DEF u
<1>4. CASE ~ (u.state = "Leader" /\ e.term = u.currentTerm)
  <2>1. r = Quiet(u) /\ (u.state = "Leader" => s.state = "Leader")
    BY <1>1, <1>2, <1>4
  <2>. QED  BY <1>0, <1>3, <2>1, RefusalGoes
<1>5. CASE u.state = "Leader" /\ e.term = u.currentTerm
  <2>1. /\ u = s /\ s.state = "Leader" /\ ServerOk(L, nt, el, p, s)
        /\ s.nextIndex \in [Server -> 1..(MaxLog + 1)] /\ s.matchIndex \in [Server -> Index]
        /\ s.currentTerm \in Nat
    BY <1>2, <1>5, HoldsTypes, NodeTypes
  \* Changes to nextIndex and to an acknowledged matchIndex keep the invariant.
  <2>2. ASSUME NEW x \in Node, x.me = s.me, x.log = s.log, x.currentTerm = s.currentTerm,
               x.votedFor = s.votedFor, x.commitIndex = s.commitIndex, x.state = "Leader",
               \A q \in Server : \/ x.matchIndex[q] = s.matchIndex[q]
                                 \/ Ack(p, q, s.currentTerm, x.matchIndex[q]) \in nt
        PROVE  Holds(L, [ns EXCEPT ![p] = x], nt, el, inh, com, ap)
    <3>1. ServerOk(L, nt, el, p, x)
      BY <2>1, <2>2 DEF ServerOk
    <3>2. \A i \in 1..x.commitIndex : CommittedAt(com, x.log, i, x.currentTerm)
      BY <2>2 DEF Holds, IndexInv
    <3>3. x.currentTerm >= s.currentTerm
      BY <2>1, <2>2
    <3>. QED  BY <2>2, <3>1, <3>2, <3>3, ServerMoves
  <2>3. CASE e.success
    <3>1. /\ g \in Node /\ g.me = s.me /\ g.log = s.log /\ g.currentTerm = s.currentTerm
          /\ g.votedFor = s.votedFor /\ g.commitIndex = s.commitIndex /\ g.state = "Leader"
          /\ g.matchIndex = [s.matchIndex EXCEPT ![e.from] =
                               IF e.matchIndex > @ THEN e.matchIndex ELSE @]
      <4>. DEFINE y == IF e.matchIndex > s.matchIndex[e.from] THEN e.matchIndex
                       ELSE s.matchIndex[e.from]
      <4>1. y \in Index /\ e.matchIndex + 1 \in 1..(MaxLog + 1)
        BY <1>0, <2>1, Constants
      <4>2. /\ [s.matchIndex EXCEPT ![e.from] = y] \in [Server -> Index]
            /\ [s.nextIndex EXCEPT ![e.from] = e.matchIndex + 1] \in [Server -> 1..(MaxLog + 1)]
        BY <1>0, <2>1, <4>1
      <4>3. g = [s EXCEPT !.nextIndex = [s.nextIndex EXCEPT ![e.from] = e.matchIndex + 1],
                          !.matchIndex = [s.matchIndex EXCEPT ![e.from] = y]]
        BY <1>0, <2>1 DEF Node
      <4>. HIDE DEF g, y
      <4>4. /\ g \in Node /\ g.me = s.me /\ g.log = s.log /\ g.currentTerm = s.currentTerm
            /\ g.votedFor = s.votedFor /\ g.commitIndex = s.commitIndex /\ g.state = s.state
            /\ g.matchIndex = [s.matchIndex EXCEPT ![e.from] = y]
        BY <1>0, <4>2, <4>3 DEF Node
      <4>. QED  BY <2>1, <4>4 DEF y
    <3>. HIDE DEF g
    <3>2. Ack(p, e.from, s.currentTerm, e.matchIndex) \in nt
      BY <1>0, <1>5, <2>1, <2>3
    <3>3. \A q \in Server : \/ g.matchIndex[q] = s.matchIndex[q]
                            \/ Ack(p, q, s.currentTerm, g.matchIndex[q]) \in nt
      BY <1>0, <2>1, <3>1, <3>2
    <3>4. Holds(L, [ns EXCEPT ![p] = g], nt, el, inh, com, ap)
      BY <2>2, <3>1, <3>3
    <3>5. r = Lead(AdvanceCommit(g))
      BY <1>1, <1>5, <2>3
    <3>. QED  BY <1>0, <2>1, <3>1, <3>4, <3>5, LeadGoes
  <2>4. CASE ~ e.success
    <3>1. /\ h \in Node /\ h.me = s.me /\ h.log = s.log /\ h.currentTerm = s.currentTerm
          /\ h.votedFor = s.votedFor /\ h.commitIndex = s.commitIndex /\ h.state = "Leader"
          /\ h.matchIndex = s.matchIndex
      BY <1>0, <1>2, <2>1, Constants DEF Node
    <3>. HIDE DEF h
    <3>2. Holds(L, [ns EXCEPT ![p] = h], nt, el, inh, com, ap)
      BY <2>2, <3>1
    <3>3. r = Lead(h)
      BY <1>1, <1>5, <2>4
    <3>. QED  BY <1>0, <2>1, <3>1, <3>2, <3>3, LeadGoes
  <2>. QED  BY <2>3, <2>4
<1>. QED  BY <1>4, <1>5
=============================================================================
