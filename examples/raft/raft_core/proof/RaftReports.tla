----------------------------- MODULE RaftReports -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* What a server reports of its Raft, and what one step does to it.        *)
(*                                                                         *)
(* After every step a server reports its term, and its commitIndex while   *)
(* it leads and has committed an entry of its own term. reported holds     *)
(* each such index, as <<the term, the index>>.                            *)
(***************************************************************************)
EXTENDS RaftProof

VARIABLE reported

\* What server s reports beside its term: 0 unless it may serve reads.
Ready(s) ==
  IF s.state = "Leader" /\ s.commitIndex > 0 /\ s.log[s.commitIndex].term = s.currentTerm
  THEN s.commitIndex ELSE 0

ReportingInit == Init /\ reported = {}

ReportingNext ==
  /\ Next
  /\ reported' = reported \cup {<<nodes'[p].currentTerm, Ready(nodes'[p])>> :
                                  p \in {q \in Server : Ready(nodes'[q]) > 0}}

ReportingSpec == ReportingInit /\ [][ReportingNext]_<<vars, reported>>

-----------------------------------------------------------------------------
\* What a step does to a term, to leadership and to a leader's commitIndex.
LEMMA LeaderStep ==
  ASSUME NEW s \in Node, NEW e, e \in LocalEvent \cup Message, NEW n, n = Step(s, e).node
  PROVE  /\ n \in Node => n.currentTerm >= s.currentTerm
         /\ n.state = "Leader" /\ s.state # "Leader" =>
              n.currentTerm > s.currentTerm \/ s.state = "Candidate"
         /\ n.state = "Leader" /\ s.state = "Leader" =>
              /\ n.currentTerm = s.currentTerm
              /\ \/ n.commitIndex = s.commitIndex
                 \/ /\ n.commitIndex > s.commitIndex
                    /\ n.log[n.commitIndex].term = n.currentTerm
<1>1. /\ s.currentTerm \in Nat /\ s.currentTerm \in Term /\ s.state \in Role
      /\ e.tag \in {"Timeout", "Restart", "ClientRequest", "RequestVote", "RequestVoteResponse",
                    "AppendEntries", "AppendEntriesResponse"}
      /\ e \in Message => e.term \in Term
  BY NodeTypes, MessageTypes, TermNat DEF LocalEvent, Node
<1>2. \A x : Quiet(x).node = x /\ Lead(x).node = x /\ \A m : Send(x, m).node = x
  BY DEF Quiet, Lead, Send
<1>3. \A x \in Node : /\ Promote(x).currentTerm = x.currentTerm
                      /\ Promote(x).state = x.state \/ (x.state = "Candidate" /\ Promote(x).state =
                           "Leader")
                      /\ x.state = "Leader" => Promote(x) = x
  BY DEF Promote, Node
<1>4. CASE e.tag = "Timeout"
  <2>1. CASE s.state # "Leader" /\ s.currentTerm < MaxTerm
    <3>. DEFINE c == [s EXCEPT !.currentTerm = @ + 1, !.state = "Candidate",
                               !.votedFor = s.me, !.votesGranted = {s.me}]
    <3>1. n = Promote(c)
      BY <1>4, <2>1 DEF Step
    <3>2. c.currentTerm = s.currentTerm + 1 /\ Promote(c).currentTerm = c.currentTerm
      BY DEF Promote, Node
    <3>. QED  BY <1>1, <2>1, <3>1, <3>2
  <2>2. CASE ~ (s.state # "Leader" /\ s.currentTerm < MaxTerm)
    <3>1. n = s
      BY <1>2, <1>4, <2>2 DEF Step
    <3>. QED  BY <1>1, <3>1
  <2>. QED  BY <2>1, <2>2
<1>5. CASE e.tag = "Restart"
  <2>1. n = [Follow(s) EXCEPT !.commitIndex = 0]
    BY <1>2, <1>5 DEF Step
  <2>2. n.currentTerm = s.currentTerm /\ n.state = "Follower"
    BY <2>1, FollowIs DEF Node
  <2>. QED  BY <1>1, <2>2
<1>6. CASE e.tag = "ClientRequest"
  <2>1. CASE s.state = "Leader" /\ Len(s.log) < MaxLog
    <3>. DEFINE x == [term |-> s.currentTerm, val |-> e.v]
                g == [s EXCEPT !.log = Append(@, x)]
    <3>1. n = AdvanceCommit(g)
      BY <1>2, <1>6, <2>1 DEF Step
    <3>2. e.v \in Value
      BY <1>6, MessageTypes DEF LocalEvent
    <3>3. g \in Node
      <4>1. Append(s.log, x) \in BSeq(Entry, MaxLog)
        BY <1>1, <2>1, <3>2, NodeTypes, BSeqIs, Constants DEF Entry
      <4>. QED  BY <4>1 DEF Node
    <3>4. g.currentTerm = s.currentTerm /\ g.state = s.state /\ g.commitIndex = s.commitIndex
      BY DEF Node
    <3>. HIDE DEF g
    <3>5. /\ n.currentTerm = g.currentTerm /\ n.state = g.state /\ n.log = g.log
          /\ n.commitIndex = g.commitIndex \/ CanCommit(g, n.commitIndex)
      BY <3>1, <3>3, AdvanceIs
    <3>. QED  BY <1>1, <2>1, <3>4, <3>5 DEF CanCommit
  <2>2. CASE ~ (s.state = "Leader" /\ Len(s.log) < MaxLog)
    <3>1. n = s
      BY <1>2, <1>6, <2>2 DEF Step
    <3>. QED  BY <1>1, <3>1
  <2>. QED  BY <2>1, <2>2
<1>7. CASE e.tag \in {"RequestVote", "RequestVoteResponse", "AppendEntries",
                      "AppendEntriesResponse"}
  <2>. DEFINE u == UpdateTerm(s, e.term)
  <2>1. e.term \in Term
    BY <1>1, <1>7 DEF LocalEvent
  <2>2. /\ u \in Node /\ u.currentTerm >= s.currentTerm /\ u.currentTerm \in Nat
        /\ u # s => u.state = "Follower"
    BY <2>1, UpdateIs, NodeTypes, TermNat
  <2>. HIDE DEF u
  <2>3. SUFFICES /\ n.currentTerm = u.currentTerm
                 /\ n.state = "Leader" => \/ u.state = "Candidate"
                                          \/ /\ u.state = "Leader"
                                             /\ \/ n.commitIndex = u.commitIndex
                                                \/ /\ n.commitIndex > u.commitIndex
                                                   /\ n.log[n.commitIndex].term = n.currentTerm
    BY <1>1, <2>2
  <2>4. CASE e.tag = "RequestVote"
    <3>1. n = u \/ n = [u EXCEPT !.votedFor = e.candidateId]
      BY <1>2, <2>4 DEF Step, u
    <3>. QED  BY <2>2, <3>1 DEF Node, Role
  <2>5. CASE e.tag = "RequestVoteResponse"
    <3>. DEFINE g == [u EXCEPT !.votesGranted = @ \cup {e.from}]
    <3>1. n = u \/ (u.state = "Candidate" /\ n = Promote(g))
      BY <1>2, <2>5 DEF Step, u
    <3>2. g.currentTerm = u.currentTerm /\ Promote(g).currentTerm = g.currentTerm
      BY <2>2 DEF Promote, Node
    <3>. QED  BY <3>1, <3>2
  <2>6. CASE e.tag = "AppendEntries"
    <3>1. CASE u.state = "Leader"
      <4>1. n = u
        BY <1>2, <2>6, <3>1 DEF Step, u
      <4>. QED  BY <3>1, <4>1
    <3>2. CASE u.state # "Leader"
      <4>1. Follow(u).state = "Follower" /\ Follow(u) \in Node /\ Follow(u).currentTerm =
              u.currentTerm
        BY <2>2, FollowIs
      <4>2. \/ n = u \/ n = Follow(u)
            \/ \E a, b : n = [Follow(u) EXCEPT !.log = a, !.commitIndex = b]
        BY <2>6, <3>2 DEF Step, Send, u
      <4>3. n.currentTerm = u.currentTerm /\ (n = u \/ n.state = "Follower")
        BY <4>1, <4>2 DEF Node
      <4>. QED  BY <3>2, <4>3
    <3>. QED  BY <3>1, <3>2
  <2>7. CASE e.tag = "AppendEntriesResponse"
    <3>. DEFINE g == [u EXCEPT !.nextIndex[e.from] = e.matchIndex + 1,
                               !.matchIndex[e.from] = IF e.matchIndex > @ THEN e.matchIndex
                                                      ELSE @]
                h == [u EXCEPT !.nextIndex[e.from] = IF @ > 1 THEN @ - 1 ELSE 1]
    <3>1. n = IF u.state = "Leader" /\ e.term = u.currentTerm
              THEN IF e.success THEN AdvanceCommit(g) ELSE h
              ELSE u
      <4>1. Step(s, e) = IF u.state = "Leader" /\ e.term = u.currentTerm
                         THEN IF e.success THEN Lead(AdvanceCommit(g)) ELSE Lead(h)
                         ELSE Quiet(u)
        BY <2>7 DEF Step, u
      <4>. HIDE DEF g, h
      <4>. QED  BY <1>2, <4>1
    <3>2. /\ g.currentTerm = u.currentTerm /\ g.commitIndex = u.commitIndex /\ g.state = u.state
          /\ h.currentTerm = u.currentTerm /\ h.commitIndex = u.commitIndex /\ h.state = u.state
      BY <2>2 DEF Node
    <3>3. /\ AdvanceCommit(g).currentTerm = g.currentTerm /\ AdvanceCommit(g).state = g.state
          /\ AdvanceCommit(g).log = g.log
          /\ AdvanceCommit(g).commitIndex = g.commitIndex \/
               CanCommit(g, AdvanceCommit(g).commitIndex)
      <4>1. g \in Node
        <5>1. /\ e \in Message /\ e.from \in Server /\ e.matchIndex \in Index
          BY <1>1, <2>7, MessageTypes DEF LocalEvent
        <5>2. e.matchIndex + 1 \in 1..(MaxLog + 1)
          BY <5>1, Constants DEF Index
        <5>. QED  BY <2>2, <5>1, <5>2 DEF Node
      <4>. QED  BY <4>1, AdvanceIs
    <3>. HIDE DEF g, h
    <3>. QED  BY <3>1, <3>2, <3>3 DEF CanCommit
  <2>. QED  BY <1>7, <2>4, <2>5, <2>6, <2>7
<1>. QED  BY <1>1, <1>4, <1>5, <1>6, <1>7

\* What a server reports was committed in its term.
LEMMA ReadyIsCommitted ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap), NEW p \in Server, Ready(ns[p]) > 0
  PROVE  /\ ns[p].state = "Leader" /\ <<ns[p].currentTerm, p>> \in el
         /\ Ready(ns[p]) \in Nat /\ Ready(ns[p]) <= Len(ns[p].log)
         /\ \E v : <<Ready(ns[p]), ns[p].currentTerm, ns[p].currentTerm, v>> \in com
<1>. DEFINE s == ns[p]
            i == s.commitIndex
            t == s.currentTerm
<1>1. /\ Ready(s) = i /\ i > 0 /\ s.state = "Leader" /\ s.log[i].term = t
  BY DEF Ready
<1>2. /\ s \in Node /\ i \in Nat /\ t \in Nat /\ t \in Term /\ <<t, p>> \in el
      /\ L \in [Term -> Seq(Entry)] /\ LeadersInv(L, el) /\ CommitsInv(L, nt, el, com)
  BY <1>1, HoldsTypes, TermNat DEF Holds, ServerOk, Node
<1>3. PICK u \in Term : i <= Len(s.log) /\ u <= t /\ <<i, u, s.log[i].term, s.log[i].val>> \in com
  BY <1>1, <1>2 DEF Holds, IndexInv, CommittedAt
<1>4. /\ i <= Len(L[u]) /\ L[u][i].term = t
  BY <1>1, <1>2, <1>3, TermNat, Constants DEF CommitsInv, CommitOk, Has
<1>5. t <= u
  BY <1>1, <1>2, <1>3, <1>4, LeaderLogOk
<1>. QED  BY <1>1, <1>2, <1>3, <1>5, TermNat

\* Commits of two terms, each of an entry of its own term, lie in their order.
LEMMA CommitsInOrder ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap),
         NEW a, NEW t, NEW v, <<a, t, t, v>> \in com,
         NEW b, NEW u, NEW w, <<b, u, u, w>> \in com, t < u
  PROVE  a <= b
<1>1. /\ L \in [Term -> Seq(Entry)] /\ LeadersInv(L, el) /\ t \in Term /\ u \in Term
      /\ t \in Nat /\ u \in Nat /\ CommitsInv(L, nt, el, com)
  BY TermNat DEF Holds, Types
<1>2. Len(L[u]) > 0
  <2>1. CommitOk(L, nt, el, <<b, u, u, w>>)
    BY <1>1 DEF CommitsInv
  <2>2. PICK k \in b..MaxLog : k <= Len(L[u])
    BY <2>1 DEF CommitOk, Has
  <2>3. b \in Index /\ b >= 1
    BY <2>1 DEF CommitOk, Holds, Types
  <2>. QED  BY <1>1, <2>2, <2>3, TermNat, LeaderLogOk
<1>3. PICK x \in Server : <<u, x>> \in el
  BY <1>1, <1>2, LeaderLogOk
<1>4. /\ a \in Nat /\ a >= 1 /\ a <= Len(L[u]) /\ L[u][a].term = t
      /\ b \in Nat /\ b >= 1 /\ b <= Len(L[u]) /\ L[u][b].term = u
  <2>1. <<a, t, t, v>>[2] <= u /\ <<b, u, u, w>>[2] <= u
    BY <1>1
  <2>2. /\ a \in Nat /\ a >= 1 /\ a <= Len(L[u]) /\ L[u][a] = [term |-> t, val |-> v]
    BY <1>1, <1>3, <2>1, CommittedIsLed
  <2>3. /\ b \in Nat /\ b >= 1 /\ b <= Len(L[u]) /\ L[u][b] = [term |-> u, val |-> w]
    BY <1>1, <1>3, <2>1, CommittedIsLed
  <2>. QED  BY <2>2, <2>3
<1>5. ASSUME b < a PROVE FALSE
  <2>1. L[u][b] = L[t][b] /\ b \in 1..Len(L[t])
    BY <1>1, <1>4, <1>5, LeaderLogOk DEF LogOk
  <2>2. L[t][b].term <= t
    BY <1>1, <2>1, LeaderLogOk
  <2>. QED  BY <1>1, <1>4, <2>1, <2>2
<1>. QED  BY <1>4, <1>5
=============================================================================
