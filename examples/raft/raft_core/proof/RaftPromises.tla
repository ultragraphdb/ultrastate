---------------------------- MODULE RaftPromises -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Raft keeps the promises on which a read without a log entry rests. Kept *)
(* is Promised of raft_reads/spec/RaftReadsFresh.tla, said of the reports  *)
(* of RaftReports.                                                         *)
(***************************************************************************)
EXTENDS RaftReports

\* What server p reports after a step, given the reports before it.
Kept(p) ==
  LET t == nodes'[p].currentTerm
      i == Ready(nodes'[p])
  IN  \* A server's term never falls.
      /\ t >= nodes[p].currentTerm
      /\ i > 0 =>
           \* A majority has reached the term of a leader.
           /\ IsMajority({q \in Server : q = p \/ nodes[q].currentTerm >= t})
           \* A term has one leader, which leads it without a break.
           /\ (\E c \in reported : c[1] = t) =>
                nodes[p].currentTerm = t /\ Ready(nodes[p]) > 0
           \* A leader commits at or above all that earlier leaders ever commit.
           /\ \A c \in reported : (c[1] <= t => c[2] <= i) /\ (c[1] > t => i <= c[2])

PromisesKept == [][\A p \in Server : Kept(p)]_<<vars, reported>>

-----------------------------------------------------------------------------
\* Each report was committed in its own term, and the term's leader has not
\* fallen behind it.
ReportsOk ==
  \A c \in reported :
    /\ c[1] \in Term /\ c[2] \in Nat /\ c[2] > 0
    /\ \E v : <<c[2], c[1], c[1], v>> \in committed
    /\ \E x \in Server : <<c[1], x>> \in elected
    /\ \A p \in Server :
         nodes[p].state = "Leader" /\ nodes[p].currentTerm = c[1] => Ready(nodes[p]) >= c[2]

ReportingInv == RaftInv /\ ReportsOk

\* One step of the cluster.
LEMMA ReportingStep ==
  ASSUME ReportingInv, RaftInv', ReportingNext
  PROVE  ReportsOk' /\ \A p \in Server : Kept(p)
<1>1. PICK L : Holds(L, nodes, net, elected, inherited, committed, applied)
  BY DEF ReportingInv, RaftInv
<1>2. PICK M : Holds(M, nodes', net', elected', inherited', committed', applied')
  BY DEF RaftInv
<1>a. PICK x \in Server : \E e : (e \in LocalEvent \/ (e \in net /\ e.to = x)) /\ Take(x, e)
  BY DEF ReportingNext, Next
<1>3. PICK e : (e \in LocalEvent \/ (e \in net /\ e.to = x)) /\ Take(x, e)
  BY <1>a
<1>. DEFINE s == nodes[x]
            n == Step(s, e).node
<1>4. /\ nodes \in [Server -> Node] /\ e \in LocalEvent \cup Message /\ ReportsOk
      /\ \A q \in Server : nodes[q] \in Node /\ nodes'[q] \in Node
                           /\ nodes[q].currentTerm \in Nat /\ nodes'[q].currentTerm \in Nat
                           /\ nodes'[q].currentTerm \in Term
  BY <1>1, <1>2, <1>3, HoldsTypes DEF ReportingInv
<1>5. /\ \A q \in Server : nodes'[q] = IF q = x THEN n ELSE nodes[q]
      /\ elected \subseteq elected' /\ committed \subseteq committed'
  BY <1>3, <1>4 DEF Take
<1>6. /\ n.currentTerm >= s.currentTerm
      /\ n.state = "Leader" /\ s.state # "Leader" =>
           n.currentTerm > s.currentTerm \/ s.state = "Candidate"
      /\ n.state = "Leader" /\ s.state = "Leader" =>
           /\ n.currentTerm = s.currentTerm
           /\ \/ n.commitIndex = s.commitIndex
              \/ n.commitIndex > s.commitIndex /\ n.log[n.commitIndex].term = n.currentTerm
  BY <1>4, <1>5, LeaderStep
<1>7. n.state = "Leader" /\ s.state = "Leader" => IsPrefix(s.log, n.log)
  BY <1>4, LeaderLogGrows
<1>. HIDE DEF n
<1>8. reported' = reported \cup {<<nodes'[p].currentTerm, Ready(nodes'[p])>> :
                                   p \in {q \in Server : Ready(nodes'[q]) > 0}}
  BY DEF ReportingNext
\* A leader's report never falls.
<1>9. n.state = "Leader" /\ s.state = "Leader" /\ Ready(s) > 0 => Ready(n) >= Ready(s)
  <2>1. SUFFICES ASSUME n.state = "Leader", s.state = "Leader", Ready(s) > 0
                 PROVE  Ready(n) >= Ready(s)
    OBVIOUS
  <2>2. /\ Ready(s) = s.commitIndex /\ s.commitIndex > 0 /\ s.commitIndex \in Nat
        /\ s.commitIndex <= Len(s.log) /\ s.log[s.commitIndex].term = s.currentTerm
        /\ Len(s.log) \in Nat
    <3>1. Ready(s) \in Nat /\ Ready(s) <= Len(s.log)
      BY <1>1, <2>1, ReadyIsCommitted
    <3>2. Ready(s) = s.commitIndex /\ s.commitIndex > 0 /\ s.log[s.commitIndex].term = s.currentTerm
      BY <2>1 DEF Ready
    <3>3. Len(s.log) \in Nat
      BY <1>4, NodeTypes
    <3>. QED  BY <3>1, <3>2, <3>3
  <2>3. s.log[s.commitIndex] = n.log[s.commitIndex]
    BY <1>7, <2>1, <2>2 DEF IsPrefix
  <2>4. n.commitIndex \in Nat
    BY <1>4, <1>5, TermNat DEF Node
  <2>. QED  BY <1>6, <2>1, <2>2, <2>3, <2>4 DEF Ready
\* Who leads a term that has a report led it before the step.
<1>10. ASSUME NEW p \in Server, nodes'[p].state = "Leader", NEW c \in reported,
              c[1] = nodes'[p].currentTerm
       PROVE  /\ nodes[p].state = "Leader" /\ nodes[p].currentTerm = c[1]
              /\ Ready(nodes[p]) >= c[2] /\ c[2] > 0 /\ c[2] \in Nat
  <2>1. PICK y \in Server : <<c[1], y>> \in elected
    BY <1>4 DEF ReportsOk
  <2>2. <<c[1], p>> \in elected'
    BY <1>2, <1>10, HoldsTypes DEF ServerOk
  <2>3. y = p
    BY <1>2, <1>4, <1>5, <1>10, <2>1, <2>2, OneLeader DEF Holds
  <2>4. nodes[p].currentTerm >= c[1] /\ (nodes[p].currentTerm = c[1] =>
          nodes[p].state # "Candidate")
    BY <1>1, <1>4, <1>10, <2>1, <2>3 DEF Holds, VotesInv
  <2>5. nodes[p].currentTerm = c[1] /\ nodes[p].state = "Leader"
    BY <1>4, <1>5, <1>6, <1>10, <2>4
  <2>. QED  BY <1>4, <2>5 DEF ReportsOk
<1>11. ReportsOk'
  <2>. SUFFICES ASSUME NEW c \in reported'
                PROVE  /\ c[1] \in Term /\ c[2] \in Nat /\ c[2] > 0
                       /\ \E v : <<c[2], c[1], c[1], v>> \in committed'
                       /\ \E y \in Server : <<c[1], y>> \in elected'
                       /\ \A p \in Server :
                            nodes'[p].state = "Leader" /\ nodes'[p].currentTerm = c[1]
                              => Ready(nodes'[p]) >= c[2]
    BY DEF ReportsOk
  <2>1. CASE c \in reported
    <3>1. ASSUME NEW p \in Server, nodes'[p].state = "Leader", nodes'[p].currentTerm = c[1]
          PROVE  Ready(nodes'[p]) >= c[2]
      <4>1. /\ nodes[p].state = "Leader" /\ Ready(nodes[p]) >= c[2] /\ c[2] > 0 /\ c[2] \in Nat
        BY <1>10, <2>1, <3>1
      <4>2. Ready(nodes[p]) \in Nat /\ Ready(nodes'[p]) \in Nat
        BY <1>4, TermNat DEF Ready, Node
      <4>. QED  BY <1>5, <1>9, <3>1, <4>1, <4>2
    <3>. QED  BY <1>4, <1>5, <2>1, <3>1 DEF ReportsOk
  <2>2. CASE c \notin reported
    <3>1. PICK q \in Server : Ready(nodes'[q]) > 0 /\ c =
                 <<nodes'[q].currentTerm, Ready(nodes'[q])>>
      BY <1>8, <2>2
    <3>2. /\ nodes'[q].state = "Leader" /\ <<c[1], q>> \in elected' /\ c[2] \in Nat
          /\ \E v : <<c[2], c[1], c[1], v>> \in committed'
      BY <1>2, <3>1, ReadyIsCommitted
    <3>3. ASSUME NEW p \in Server, nodes'[p].state = "Leader", nodes'[p].currentTerm = c[1]
          PROVE  p = q
      <4>1. <<c[1], p>> \in elected' /\ c[1] \in Term
        BY <1>2, <1>4, <3>1, <3>3, HoldsTypes DEF ServerOk
      <4>. QED  BY <1>2, <3>2, <4>1, OneLeader DEF Holds
    <3>. QED  BY <1>4, <3>1, <3>2, <3>3
  <2>. QED  BY <2>1, <2>2
<1>12. ASSUME NEW p \in Server PROVE Kept(p)
  <2>. DEFINE t == nodes'[p].currentTerm
              i == Ready(nodes'[p])
  <2>1. t >= nodes[p].currentTerm
    BY <1>4, <1>5, <1>6
  <2>2. ASSUME i > 0
        PROVE  /\ IsMajority({q \in Server : q = p \/ nodes[q].currentTerm >= t})
               /\ (\E c \in reported : c[1] = t) => nodes[p].currentTerm = t /\ Ready(nodes[p]) > 0
               /\ \A c \in reported : (c[1] <= t => c[2] <= i) /\ (c[1] > t => i <= c[2])
    <3>1. /\ nodes'[p].state = "Leader" /\ <<t, p>> \in elected' /\ i \in Nat /\ t \in Term
          /\ \E v : <<i, t, t, v>> \in committed'
      BY <1>2, <1>4, <2>2, ReadyIsCommitted
    <3>2. PICK Q \in Quorum : \A q \in Q : q = p \/ nodes[q].currentTerm >= t
      <4>1. CASE p = x
        <5>1. PICK Q \in Quorum : \A q \in Q : q = p \/ Grant(net', q, p, t)
          BY <1>2, <3>1 DEF Holds, VotesInv
        <5>2. \A q \in Q : q = p \/ nodes'[q].currentTerm >= t
          BY <1>2, <3>1, <5>1 DEF Holds, VotesInv, Quorum
        <5>. QED  BY <1>5, <4>1, <5>2 DEF Quorum
      <4>2. CASE p # x
        <5>1. nodes'[p] = nodes[p] /\ <<t, p>> \in elected
          BY <1>1, <1>5, <3>1, <4>2, HoldsTypes DEF ServerOk
        <5>2. PICK Q \in Quorum : \A q \in Q : q = p \/ Grant(net, q, p, t)
          BY <1>1, <3>1, <5>1 DEF Holds, VotesInv
        <5>3. \A q \in Q : q = p \/ nodes[q].currentTerm >= t
          BY <1>1, <3>1, <5>2 DEF Holds, VotesInv, Quorum
        <5>. QED  BY <5>3
      <4>. QED  BY <4>1, <4>2
    <3>3. IsMajority({q \in Server : q = p \/ nodes[q].currentTerm >= t})
      <4>1. Q \subseteq {q \in Server : q = p \/ nodes[q].currentTerm >= t} /\ IsMajority(Q)
        BY <3>2 DEF Quorum
      <4>2. {q \in Server : q = p \/ nodes[q].currentTerm >= t} \in Quorum
        BY <4>1, QuorumGrows
      <4>. QED  BY <4>2 DEF Quorum
    <3>4. (\E c \in reported : c[1] = t) => nodes[p].currentTerm = t /\ Ready(nodes[p]) > 0
      <4>1. Ready(nodes[p]) \in Nat
        BY <1>4, TermNat DEF Ready, Node
      <4>. QED  BY <1>10, <3>1, <4>1
    <3>5. ASSUME NEW c \in reported PROVE (c[1] <= t => c[2] <= i) /\ (c[1] > t => i <= c[2])
      <4>1. /\ c \in reported' /\ c[1] \in Nat /\ c[2] \in Nat /\ t \in Nat
            /\ \E v : <<c[2], c[1], c[1], v>> \in committed'
        BY <1>4, <1>5, <1>8, <3>5, TermNat DEF ReportsOk
      <4>2. CASE c[1] = t
        BY <1>11, <3>1, <4>1, <4>2 DEF ReportsOk
      <4>3. CASE c[1] < t
        BY <1>2, <3>1, <4>1, <4>3, CommitsInOrder
      <4>4. CASE c[1] > t
        BY <1>2, <3>1, <4>1, <4>4, CommitsInOrder
      <4>. QED  BY <4>1, <4>2, <4>3, <4>4
    <3>. QED  BY <3>3, <3>4, <3>5
  <2>. QED  BY <2>1, <2>2 DEF Kept
<1>. QED  BY <1>11, <1>12

LEMMA ReportingInvInit == ReportingInit => ReportingInv
BY InvInit DEF ReportingInit, ReportingInv, ReportsOk

LEMMA ReportingInvNext == ReportingInv /\ [ReportingNext]_<<vars, reported>> => ReportingInv'
<1>1. CASE UNCHANGED <<vars, reported>>
  BY <1>1, InvNext DEF ReportingInv, ReportsOk, vars
<1>2. CASE ReportingNext
  BY <1>2, InvNext, ReportingStep DEF ReportingInv, ReportingNext
<1>. QED  BY <1>1, <1>2

THEOREM ReportsHold == ReportingSpec => []ReportingInv
BY ReportingInvInit, ReportingInvNext, PTL DEF ReportingSpec

THEOREM RaftKeepsPromises == ReportingSpec => PromisesKept
<1>1. ReportingInv /\ ReportingInv' /\ [ReportingNext]_<<vars, reported>>
        => [\A p \in Server : Kept(p)]_<<vars, reported>>
  BY ReportingStep DEF ReportingInv
<1>. QED  BY <1>1, ReportsHold, PTL DEF ReportingSpec, PromisesKept
=============================================================================
