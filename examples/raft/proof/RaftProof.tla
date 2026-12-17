----------------------------- MODULE RaftProof ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Every state of every behaviour keeps the invariant, and the invariant   *)
(* implies the claims of RaftCluster: the theorems, for every number of    *)
(* servers and every largest term, log length and command.                 *)
(***************************************************************************)
EXTENDS RaftAppends

LEMMA InvInit == Init => RaftInv
<1>. SUFFICES ASSUME Init PROVE RaftInv
  OBVIOUS
<1>. DEFINE L == [t \in Term |-> <<>>]
<1>1. /\ net = {} /\ elected = {} /\ inherited = {} /\ committed = {} /\ applied = {}
      /\ \A p \in Server : nodes[p] = InitNode(p)
  BY DEF Init
<1>2. \A p \in Server :
        /\ InitNode(p) \in Node /\ InitNode(p).me = p /\ InitNode(p).log = <<>>
        /\ InitNode(p).state = "Follower" /\ InitNode(p).commitIndex = 0
  <2>1. <<>> \in BSeq(Entry, MaxLog) /\ 0 \in Term /\ 0 \in Index /\ 1 \in 1..(MaxLog + 1)
    BY BSeqIs, Constants DEF Term, Index
  <2>. QED  BY <2>1 DEF InitNode, Node, Role, OptServer
<1>3. /\ L \in [Term -> Seq(Entry)] /\ \A t \in Term : L[t] = <<>>
      /\ nodes \in [Server -> Node]
  BY <1>2 DEF Init
<1>4. \A k, t, q : ~ Accepted(L, net, elected, q, k, t)
  BY <1>1 DEF Accepted
<1>5. LeadersInv(L, elected) /\ ServersInv(L, nodes, net, elected)
  BY <1>1, <1>2, <1>3 DEF LeadersInv, ServersInv, ServerOk, LogOk
<1>6. /\ VotesInv(nodes, net, elected) /\ RequestsInv(nodes, net)
      /\ AppendsInv(L, net, elected, committed) /\ AcksInv(L, nodes, net, elected)
  BY <1>1 DEF VotesInv, Grant, RequestsInv, AppendsInv, AcksInv
<1>7. /\ KeepsInv(L, nodes, net, elected) /\ VotersInv(L, nodes, net, elected)
      /\ CompleteInv(L, nodes, net, elected) /\ CommitsInv(L, net, elected, committed)
      /\ InheritedInv(L, elected, inherited) /\ AppliedInv(committed, applied)
  BY <1>1, <1>4 DEF KeepsInv, VotersInv, CompleteInv, CommitsInv, InheritedInv, AppliedInv
<1>8. IndexInv(nodes, committed)
  BY <1>1, <1>2 DEF IndexInv
<1>9. Types(nodes, net, elected, inherited, committed, applied)
  BY <1>1, <1>3 DEF Types
<1>. HIDE DEF L
<1>10. Holds(L, nodes, net, elected, inherited, committed, applied)
  BY <1>3, <1>5, <1>6, <1>7, <1>8, <1>9 DEF Holds
<1>. QED  BY <1>3, <1>10 DEF RaftInv

LEMMA StepGoes ==
  ASSUME NEW L, Holds(L, nodes, net, elected, inherited, committed, applied),
         NEW p \in Server, NEW e, e \in LocalEvent \/ (e \in net /\ e.to = p)
  PROVE  Goes(nodes, net, elected, inherited, committed, applied, p, Step(nodes[p], e))
<1>1. CASE e \in LocalEvent
  <2>1. e.tag \in {"Timeout", "Restart", "ClientRequest"}
    BY <1>1 DEF LocalEvent
  <2>. QED  BY <1>1, <2>1, TimeoutGoes, RestartGoes, CommandGoes
<1>2. CASE e \in net /\ e.to = p
  <2>1. e \in Message
    BY <1>2, HoldsTypes
  <2>2. e.tag \in {"RequestVote", "RequestVoteResponse", "AppendEntries",
                   "AppendEntriesResponse"}
    BY <2>1, MessageTypes
  <2>. QED  BY <1>2, <2>2, RequestVoteGoes, VoteGoes, AppendGoes, AckGoes
<1>. QED  BY <1>1, <1>2

LEMMA InvNext == RaftInv /\ [Next]_vars => RaftInv'
<1>1. CASE UNCHANGED vars
  BY <1>1 DEF vars, RaftInv
<1>2. ASSUME RaftInv, Next PROVE RaftInv'
  <2>1. PICK L \in [Term -> Seq(Entry)] :
               Holds(L, nodes, net, elected, inherited, committed, applied)
    BY <1>2 DEF RaftInv
  <2>a. PICK p \in Server : \E e : (e \in LocalEvent \/ (e \in net /\ e.to = p)) /\ Take(p, e)
    BY <1>2 DEF Next
  <2>2. PICK e : (e \in LocalEvent \/ (e \in net /\ e.to = p)) /\ Take(p, e)
    BY <2>a
  <2>. DEFINE r == Step(nodes[p], e)
  <2>3. Goes(nodes, net, elected, inherited, committed, applied, p, r)
    BY <2>1, <2>2, StepGoes
  <2>4. /\ nodes' = [nodes EXCEPT ![p] = r.node]
        /\ net' = net \cup Range(r.out)
        /\ elected' = Elected(p, nodes[p], r, elected)
        /\ inherited' = Inherited(nodes[p], r, inherited)
        /\ committed' = committed \cup NewlyCommitted(r.node, net, r.out)
        /\ applied' = applied \cup NewlyApplied(nodes[p], r.node)
    BY <2>2 DEF Take, Elected, Inherited
  <2>. HIDE DEF r
  <2>5. PICK M \in [Term -> Seq(Entry)] :
               Holds(M, nodes', net', elected', inherited', committed', applied')
    BY <2>3, <2>4 DEF Goes, Ends
  <2>. QED  BY <2>5 DEF RaftInv
<1>. QED  BY <1>1, <1>2

THEOREM RaftInvariant == Spec => []RaftInv
BY InvInit, InvNext, PTL DEF Spec

-----------------------------------------------------------------------------
(***************************************************************************)
(* The claims.                                                             *)
(***************************************************************************)
LEMMA InvTypes == RaftInv => TypeOK
BY DEF RaftInv, Holds, Types, TypeOK

THEOREM TypesHold == Spec => []TypeOK
BY InvTypes, RaftInvariant, PTL

LEMMA InvElects == RaftInv => ElectionSafety
<1>. SUFFICES ASSUME RaftInv, NEW x \in elected, NEW y \in elected, x[1] = y[1]
              PROVE  x[2] = y[2]
  BY DEF ElectionSafety
<1>1. PICK L : Holds(L, nodes, net, elected, inherited, committed, applied)
  BY DEF RaftInv
<1>2. /\ x[1] \in Term /\ x[2] \in Server /\ y[2] \in Server
      /\ <<x[1], x[2]>> \in elected /\ <<x[1], y[2]>> \in elected
  BY <1>1 DEF Holds, Types
<1>. QED  BY <1>1, <1>2, OneLeader DEF Holds

THEOREM OneLeaderPerTerm == Spec => []ElectionSafety
BY InvElects, RaftInvariant, PTL

LEMMA InvMatches == RaftInv => LogMatching
<1>. SUFFICES ASSUME RaftInv, NEW p \in Server, NEW q \in Server, NEW i \in 1..MaxLog,
                     i <= Len(nodes[p].log), i <= Len(nodes[q].log),
                     nodes[p].log[i].term = nodes[q].log[i].term
              PROVE  \A j \in 1..i : nodes[p].log[j] = nodes[q].log[j]
  BY DEF LogMatching
<1>1. PICK L : Holds(L, nodes, net, elected, inherited, committed, applied)
  BY DEF RaftInv
<1>2. /\ nodes[p].log \in Seq(Entry) /\ nodes[q].log \in Seq(Entry)
      /\ LogOk(L, nodes[p].log) /\ LogOk(L, nodes[q].log) /\ i \in Nat /\ i >= 1
  BY <1>1, HoldsTypes, Constants DEF ServerOk
<1>. QED  BY <1>2, LogsAgree

THEOREM LogsMatch == Spec => []LogMatching
BY InvMatches, RaftInvariant, PTL

LEMMA InvCompletes == RaftInv => LeaderCompleteness
<1>. SUFFICES ASSUME RaftInv, NEW c \in committed
              PROVE  /\ \A x \in elected : x[1] > c[2] => <<x[1], c[1], c[3], c[4]>> \in inherited
                     /\ \A p \in Server :
                          (nodes[p].state = "Leader" /\ nodes[p].currentTerm > c[2])
                            => /\ c[1] <= Len(nodes[p].log)
                               /\ nodes[p].log[c[1]] = [term |-> c[3], val |-> c[4]]
  BY DEF LeaderCompleteness
<1>1. PICK L : Holds(L, nodes, net, elected, inherited, committed, applied)
  BY DEF RaftInv
<1>2. /\ c \in Index \X Term \X Term \X Value /\ c[2] \in Nat /\ L \in [Term -> Seq(Entry)]
      /\ c[3] \in Term /\ c[4] \in Value
  BY <1>1, TermNat DEF Holds, Types
\* The entry's own term is at most the one it was committed in.
<1>3. c[3] <= c[2]
  <2>1. /\ c[1] \in Nat /\ c[1] >= 1 /\ c[1] <= Len(L[c[2]])
        /\ L[c[2]][c[1]] = [term |-> c[3], val |-> c[4]]
    BY <1>1, <1>2, TermNat, Constants DEF Holds, CommitsInv, CommitOk, Has
  <2>2. LeadersInv(L, elected) /\ c[1] \in 1..Len(L[c[2]])
    BY <1>1, <1>2, <2>1 DEF Holds
  <2>3. L[c[2]][c[1]].term <= c[2]
    BY <1>2, <2>2, LeaderLogOk
  <2>. QED  BY <2>1, <2>3
<1>4. ASSUME NEW x \in elected, x[1] > c[2] PROVE <<x[1], c[1], c[3], c[4]>> \in inherited
  <2>1. x[1] \in Term /\ x[1] \in Nat /\ x[2] \in Server /\ <<x[1], x[2]>> \in elected
    BY <1>1, TermNat DEF Holds, Types
  <2>2. /\ c[1] \in Nat /\ c[1] >= 1 /\ c[1] <= Len(L[x[1]])
        /\ L[x[1]][c[1]] = [term |-> c[3], val |-> c[4]]
    BY <1>1, <1>2, <1>4, <2>1, CommittedIsLed
  <2>3. c[1] \in 1..Len(L[x[1]]) /\ L[x[1]][c[1]].term < x[1]
    BY <1>2, <1>3, <1>4, <2>1, <2>2, TermNat
  <2>. QED  BY <1>1, <2>1, <2>2, <2>3 DEF Holds, InheritedInv
<1>5. ASSUME NEW p \in Server, nodes[p].state = "Leader", nodes[p].currentTerm > c[2]
      PROVE  /\ c[1] <= Len(nodes[p].log)
             /\ nodes[p].log[c[1]] = [term |-> c[3], val |-> c[4]]
  <2>1. /\ nodes[p].currentTerm \in Term /\ nodes[p].currentTerm \in Nat
        /\ <<nodes[p].currentTerm, p>> \in elected /\ nodes[p].log = L[nodes[p].currentTerm]
    BY <1>1, <1>5, HoldsTypes DEF ServerOk
  <2>. QED  BY <1>1, <1>2, <1>5, <2>1, CommittedIsLed
<1>. QED  BY <1>4, <1>5

THEOREM LeadersComplete == Spec => []LeaderCompleteness
BY InvCompletes, RaftInvariant, PTL

LEMMA InvApplies == RaftInv => AppliedCommitted
BY DEF RaftInv, Holds, AppliedInv, AppliedCommitted

THEOREM AppliedIsCommitted == Spec => []AppliedCommitted
BY InvApplies, RaftInvariant, PTL

\* Two entries committed at one index are the same.
LEMMA CommittedOnce ==
  ASSUME NEW L, Holds(L, nodes, net, elected, inherited, committed, applied),
         NEW c \in committed, NEW d \in committed, c[1] = d[1], c[2] <= d[2]
  PROVE  c[3] = d[3] /\ c[4] = d[4]
<1>1. /\ d \in Index \X Term \X Term \X Value /\ d[2] \in Term /\ d[2] \in Nat
      /\ L \in [Term -> Seq(Entry)] /\ LeadersInv(L, elected)
  BY TermNat DEF Holds, Types
<1>2. /\ d[1] >= 1 /\ d[1] \in Nat /\ d[1] <= Len(L[d[2]])
      /\ L[d[2]][d[1]] = [term |-> d[3], val |-> d[4]]
  BY <1>1, TermNat, Constants DEF Holds, CommitsInv, CommitOk, Has
<1>3. PICK x \in Server : <<d[2], x>> \in elected
  BY <1>1, <1>2, LeaderLogOk
<1>4. L[d[2]][c[1]] = [term |-> c[3], val |-> c[4]]
  BY <1>1, <1>3, CommittedIsLed
<1>. QED  BY <1>2, <1>4

LEMMA InvSafe == RaftInv => StateMachineSafety
<1>. SUFFICES ASSUME RaftInv, NEW a \in applied, NEW b \in applied, a[1] = b[1]
              PROVE  a[2] = b[2] /\ a[3] = b[3]
  BY DEF StateMachineSafety
<1>1. PICK L : Holds(L, nodes, net, elected, inherited, committed, applied)
  BY DEF RaftInv
<1>2. PICK c \in committed : c[1] = a[1] /\ c[3] = a[2] /\ c[4] = a[3]
  BY <1>1 DEF Holds, AppliedInv
<1>3. PICK d \in committed : d[1] = b[1] /\ d[3] = b[2] /\ d[4] = b[3]
  BY <1>1 DEF Holds, AppliedInv
<1>4. c[2] \in Nat /\ d[2] \in Nat
  BY <1>1, TermNat DEF Holds, Types
<1>5. c[2] <= d[2] \/ d[2] <= c[2]
  BY <1>4
<1>. QED  BY <1>1, <1>2, <1>3, <1>5, CommittedOnce

THEOREM StateMachinesAgree == Spec => []StateMachineSafety
BY InvSafe, RaftInvariant, PTL

-----------------------------------------------------------------------------
\* Any step that keeps a leader adds at most one entry to its log.
LEMMA LeaderLogGrows ==
  ASSUME NEW s \in Node, NEW e, e \in LocalEvent \cup Message, s.state = "Leader",
         Step(s, e).node.state = "Leader"
  PROVE  IsPrefix(s.log, Step(s, e).node.log)
<1>. DEFINE n == Step(s, e).node
<1>1. /\ s.log \in Seq(Entry) /\ Len(s.log) \in Nat
      /\ e.tag \in {"Timeout", "Restart", "ClientRequest", "RequestVote", "RequestVoteResponse",
                    "AppendEntries", "AppendEntriesResponse"}
      /\ e \in Message => e.term \in Term
  BY NodeTypes, MessageTypes DEF LocalEvent
<1>2. SUFFICES n.log = s.log \/ \E x : n.log = Append(s.log, x)
  BY <1>1 DEF IsPrefix
<1>3. CASE e.tag \in {"Timeout", "Restart"}
  <2>1. e.tag = "Timeout" => n = s
    BY DEF Step, Quiet
  <2>2. e.tag = "Restart" => n.log = s.log
    <3>1. e.tag = "Restart" => n = [Follow(s) EXCEPT !.commitIndex = 0]
      BY DEF Step, Quiet
    <3>. QED  BY <3>1, FollowIs DEF Node
  <2>. QED  BY <1>3, <2>1, <2>2
<1>4. CASE e.tag = "ClientRequest"
  <2>. DEFINE x == [term |-> s.currentTerm, val |-> e.v]
              g == [s EXCEPT !.log = Append(@, x)]
  <2>1. CASE Len(s.log) < MaxLog
    <3>1. Step(s, e) = Lead(AdvanceCommit(g))
      BY <1>4, <2>1 DEF Step
    <3>2. Lead(AdvanceCommit(g)).node = AdvanceCommit(g)
      BY DEF Lead, Quiet
    <3>3. g.log = Append(s.log, x) /\ AdvanceCommit(g).log = g.log
      BY DEF Node, AdvanceCommit
    <3>. QED  BY <3>1, <3>2, <3>3
  <2>2. CASE ~ (Len(s.log) < MaxLog)
    BY <1>4, <2>2 DEF Step, Quiet
  <2>. QED  BY <2>1, <2>2
<1>5. CASE e.tag \in {"RequestVote", "RequestVoteResponse", "AppendEntries",
                      "AppendEntriesResponse"}
  <2>. DEFINE u == UpdateTerm(s, e.term)
  <2>1. e.term \in Term
    BY <1>1, <1>5 DEF LocalEvent
  <2>2. u \in Node /\ u.log = s.log /\ (u.state # "Follower" => u = s)
    BY <2>1, UpdateIs
  <2>. HIDE DEF u
  <2>3. CASE e.tag = "RequestVote"
    <3>1. n = u \/ n = [u EXCEPT !.votedFor = e.candidateId]
      BY <2>3 DEF Step, Send, Quiet, u
    <3>. QED  BY <2>2, <3>1 DEF Node
  <2>4. CASE e.tag = "RequestVoteResponse"
    <3>1. u.state # "Candidate"
      BY <2>2
    <3>2. n = u
      BY <2>4, <3>1 DEF Step, Quiet, u
    <3>. QED  BY <2>2, <3>2
  <2>5. CASE e.tag = "AppendEntries"
    <3>1. CASE u.state = "Leader"
      <4>1. n = u
        BY <2>5, <3>1 DEF Step, Send, Quiet, u
      <4>. QED  BY <2>2, <4>1
    <3>2. CASE u.state # "Leader"
      <4>1. Follow(u).state = "Follower" /\ Follow(u) \in Node
        BY <2>2, FollowIs
      <4>2. \/ n = u \/ n = Follow(u)
            \/ \E a, b : n = [Follow(u) EXCEPT !.log = a, !.commitIndex = b]
        BY <2>5, <3>2 DEF Step, Send, u
      <4>. QED  BY <2>2, <3>2, <4>1, <4>2 DEF Node
    <3>. QED  BY <3>1, <3>2
  <2>6. CASE e.tag = "AppendEntriesResponse"
    <3>. DEFINE g == [u EXCEPT !.nextIndex[e.from] = e.matchIndex + 1,
                               !.matchIndex[e.from] = IF e.matchIndex > @ THEN e.matchIndex
                                                      ELSE @]
                h == [u EXCEPT !.nextIndex[e.from] = IF @ > 1 THEN @ - 1 ELSE 1]
    <3>1. Step(s, e) = IF u.state = "Leader" /\ e.term = u.currentTerm
                       THEN IF e.success THEN Lead(AdvanceCommit(g)) ELSE Lead(h)
                       ELSE Quiet(u)
      BY <2>6 DEF Step, u
    <3>2. \A x : Lead(x).node = x /\ Quiet(x).node = x
      BY DEF Lead, Quiet
    <3>3. g.log = u.log /\ h.log = u.log /\ \A x : g.log = x => AdvanceCommit(g).log = x
      <4>1. g.log = u.log /\ h.log = u.log
        BY <2>2 DEF Node
      <4>2. AdvanceCommit(g).log = g.log
        BY <2>2 DEF AdvanceCommit, Node
      <4>. QED  BY <4>1, <4>2
    <3>. HIDE DEF g, h
    <3>. QED  BY <2>2, <3>1, <3>2, <3>3
  <2>. QED  BY <1>5, <2>3, <2>4, <2>5, <2>6
<1>. QED  BY <1>1, <1>3, <1>4, <1>5

LEMMA NextAppends == TypeOK /\ [Next]_vars => [LeaderAppendOnlyStep]_vars
<1>. SUFFICES ASSUME TypeOK, Next, NEW q \in Server, nodes[q].state = "Leader",
                     nodes'[q].state = "Leader"
              PROVE  IsPrefix(nodes[q].log, nodes'[q].log)
  BY DEF LeaderAppendOnlyStep
<1>a. PICK p \in Server : \E e : (e \in LocalEvent \/ e \in net) /\ Take(p, e)
  BY DEF Next
<1>1. PICK e : (e \in LocalEvent \/ e \in net) /\ Take(p, e)
  BY <1>a
<1>2. nodes \in [Server -> Node] /\ nodes[q] \in Node /\ e \in LocalEvent \cup Message
  BY <1>1 DEF TypeOK
<1>3. nodes' = [nodes EXCEPT ![p] = Step(nodes[p], e).node]
  BY <1>1 DEF Take
<1>4. CASE q = p
  BY <1>2, <1>3, <1>4, LeaderLogGrows
<1>5. CASE q # p
  <2>1. nodes'[q] = nodes[q] /\ Len(nodes[q].log) \in Nat
    BY <1>2, <1>3, <1>5, NodeTypes
  <2>. QED  BY <2>1 DEF IsPrefix
<1>. QED  BY <1>4, <1>5

THEOREM LeadersOnlyAppend == Spec => LeaderAppendOnly
BY NextAppends, TypesHold, PTL DEF Spec, LeaderAppendOnly
=============================================================================
