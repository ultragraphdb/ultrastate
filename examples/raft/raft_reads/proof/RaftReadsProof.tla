--------------------------- MODULE RaftReadsProof ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The claims of RaftReadsCluster hold in every state, for every number of *)
(* servers and every largest term, index and number of reads.              *)
(***************************************************************************)
EXTENDS RaftReadsCluster, RaftReadsMajorities

\* Every server counted, and every answer on its way, was still there.
Inv == /\ TypeOK
       /\ \A p \in Server : nodes[p].me = p
       /\ EndsWithItsTerm
       /\ MajorityWasStillThere
       /\ \A p \in Server : \A q \in nodes[p].answers :
            q = p \/ <<p, nodes[p].term, nodes[p].sent, q>> \in still
       /\ \A m \in net : m.tag = "Answer" => <<m.to, m.term, m.read, m.from>> \in still

LEMMA RangeIs ==
  Range(<<>>) = {} /\ \A x : Range(<<x>>) = {x}
BY DEF Range

LEMMA InvInit == Init => Inv
<1>. SUFFICES ASSUME Init PROVE Inv
  OBVIOUS
<1>1. \A p \in Server : InitNode(p) \in Node
  BY Constants DEF InitNode, Node, Term, Index, Read
<1>. QED  BY <1>1 DEF Init, Inv, TypeOK, EndsWithItsTerm, MajorityWasStillThere, InitNode

LEMMA InvNext == Inv /\ [Next]_vars => Inv'
<1>1. CASE UNCHANGED vars
  BY <1>1 DEF vars, Inv, TypeOK, EndsWithItsTerm, MajorityWasStillThere
<1>2. ASSUME Inv, Next PROVE Inv'
  <2>a. PICK p \in Server : \E e : (e \in LocalEvent \/ (e \in net /\ e.to = p)) /\ Take(p, e)
    BY <1>2 DEF Next
  <2>1. PICK e : (e \in LocalEvent \/ (e \in net /\ e.to = p)) /\ Take(p, e)
    BY <2>a
  <2>. DEFINE s == nodes[p]
              r == Step(s, e)
  <2>2. /\ s \in Node /\ s.me = p /\ nodes \in [Server -> Node] /\ net \subseteq Message
        /\ asked \subseteq Server \X Term \X Read
        /\ still \subseteq Server \X Term \X Read \X Server
        /\ answered \subseteq Server \X Term \X Read
        /\ e \in Event /\ (e.tag \in {"Check", "Answer"} => e \in net /\ e.to = p /\ e \in Message)
    BY <1>2, <2>1 DEF Inv, TypeOK, Event, LocalEvent
  <2>3. /\ nodes' = [nodes EXCEPT ![p] = r.node]
        /\ net' = net \cup Range(r.out)
        /\ asked' = IF r.node.sent > s.sent THEN asked \cup
             {<<p, r.node.term, r.node.sent>>} ELSE asked
        /\ answered' = IF r.node.done > s.done THEN answered \cup {<<p, r.node.term, r.node.done>>}
                       ELSE answered
        /\ still' = IF e.tag = "Check" /\ s.term = e.term
                    THEN still \cup {<<e.from, e.term, e.read, p>>} ELSE still
    BY <2>1 DEF Take
  <2>4. /\ r.node \in Node /\ r.node.me = p
        /\ \A m \in Range(r.out) : m \in Message
    BY <2>2, StepTypes DEF Range
  <2>5. /\ r.node.term \in Term /\ r.node.sent \in Read /\ r.node.done \in Read
        /\ r.node.answers \in SUBSET Server
        /\ s.sent \in Nat /\ s.done \in Nat /\ r.node.sent \in Nat /\ r.node.done \in Nat
    BY <2>2, <2>4, Constants DEF Node, Read
  <2>. HIDE DEF r
  <2>6. TypeOK'
    <3>1. still' \subseteq Server \X Term \X Read \X Server
      BY <2>2, <2>3 DEF Message
    <3>. QED  BY <2>2, <2>3, <2>4, <2>5, <3>1 DEF TypeOK
  <2>7. \A q \in Server : nodes'[q] = IF q = p THEN r.node ELSE nodes[q]
    BY <2>2, <2>3
  <2>8. (\A q \in Server : nodes[q].me = q)'
    BY <1>2, <2>4, <2>7 DEF Inv
  <2>9. asked \subseteq asked' /\ still \subseteq still'
    BY <2>3
  <2>10. /\ \A q \in s.answers : q = p \/ <<p, s.term, s.sent, q>> \in still
         /\ s.sent > 0 => <<p, s.term, s.sent>> \in asked
         /\ \A m \in net : m.tag = "Answer" => <<m.to, m.term, m.read, m.from>> \in still
    BY <1>2 DEF Inv, EndsWithItsTerm
  \* It is enough to look at the server that takes the step and at what it sends.
  <2>11. ASSUME r.node.sent > 0 => <<p, r.node.term, r.node.sent>> \in asked',
                \A q \in r.node.answers : q = p \/ <<p, r.node.term, r.node.sent, q>> \in still',
                \A m \in Range(r.out) : m.tag = "Answer" => <<m.to, m.term, m.read, m.from>> \in
                  still',
                r.node.done > s.done => r.node.done = r.node.sent /\ IsMajority(r.node.answers)
         PROVE  Inv'
    <3>1. EndsWithItsTerm'
      BY <1>2, <2>7, <2>9, <2>11 DEF Inv, EndsWithItsTerm
    <3>2. (\A q \in Server : \A x \in nodes[q].answers :
             x = q \/ <<q, nodes[q].term, nodes[q].sent, x>> \in still)'
      BY <1>2, <2>7, <2>9, <2>11 DEF Inv
    <3>3. (\A m \in net : m.tag = "Answer" => <<m.to, m.term, m.read, m.from>> \in still)'
      BY <2>3, <2>9, <2>10, <2>11
    <3>4. MajorityWasStillThere'
      <4>. SUFFICES ASSUME NEW q \in Server, NEW t \in Term, NEW n \in Read, <<q, t, n>> \in
                             answered'
                    PROVE  IsMajority({x \in Server : x = q \/ <<q, t, n, x>> \in still'})
        BY DEF MajorityWasStillThere
      <4>1. CASE <<q, t, n>> \in answered
        <5>1. IsMajority({x \in Server : x = q \/ <<q, t, n, x>> \in still})
          BY <1>2, <4>1 DEF Inv, MajorityWasStillThere
        <5>. QED  BY <2>9, <5>1, MoreIsMajority
      <4>2. CASE <<q, t, n>> \notin answered
        <5>1. r.node.done > s.done /\ q = p /\ t = r.node.term /\ n = r.node.done
          BY <2>3, <4>2
        <5>2. r.node.answers \subseteq {x \in Server : x = q \/ <<q, t, n, x>> \in still'}
          BY <2>5, <2>11, <5>1
        <5>. QED  BY <2>5, <2>11, <5>1, <5>2, MoreIsMajority
      <4>. QED  BY <4>1, <4>2
    <3>. QED  BY <2>6, <2>8, <3>1, <3>2, <3>3, <3>4 DEF Inv
  <2>12. InitNode(p).sent = 0 /\ InitNode(p).answers = {}
    BY DEF InitNode
  <2>13. CASE /\ r.out = <<>> /\ r.node.done <= s.done
              /\ \/ r.node = s
                 \/ e.tag = "Raft" /\ e.term = s.term /\ e.ready > 0 /\ r.node =
                      [s EXCEPT !.ready = e.ready]
                 \/ /\ e.tag = "Raft" /\ ~ (e.term = s.term /\ e.ready > 0)
                    /\ r.node = [s EXCEPT !.term = e.term, !.ready = e.ready, !.sent = 0, !.done =
                         0,
                                        !.index = 0, !.answers = {}]
                 \/ e.tag = "Restart" /\ r.node = InitNode(s.me)
    <3>1. \/ r.node.term = s.term /\ r.node.sent = s.sent /\ r.node.answers = s.answers
          \/ r.node.sent = 0 /\ r.node.answers = {}
      BY <2>2, <2>12, <2>13 DEF Node, InitNode
    <3>2. ~ (r.node.done > s.done)
      BY <2>5, <2>13
    <3>. QED  BY <2>9, <2>10, <2>11, <2>13, <3>1, <3>2, RangeIs
  <2>14. CASE /\ e.tag = "Ask" /\ s.sent = s.done
              /\ r.node.term = s.term /\ r.node.sent = s.sent + 1 /\ r.node.answers = {s.me}
              /\ r.node.done = s.done \/ (r.node.done = r.node.sent /\ IsMajority(r.node.answers))
              /\ \A i \in DOMAIN r.out : r.out[i].tag = "Check"
    <3>1. <<p, r.node.term, r.node.sent>> \in asked'
      BY <2>3, <2>5, <2>14
    <3>2. \A m \in Range(r.out) : m.tag # "Answer"
      BY <2>14 DEF Range
    <3>. QED  BY <2>2, <2>5, <2>11, <2>14, <3>1, <3>2
  <2>15. CASE /\ e.tag = "Check" /\ e.term = s.term /\ r.node = s
              /\ r.out = <<[tag |-> "Answer", to |-> e.from, from |-> s.me,
                            term |-> s.term, read |-> e.read]>>
    <3>1. <<e.from, e.term, e.read, p>> \in still'
      BY <2>3, <2>15
    <3>2. ~ (r.node.done > s.done)
      BY <2>5, <2>15
    <3>3. \A m \in Range(r.out) : <<m.to, m.term, m.read, m.from>> \in still'
      BY <2>2, <2>15, <3>1, RangeIs
    <3>. QED  BY <2>9, <2>10, <2>11, <2>15, <3>2, <3>3
  <2>16. CASE /\ e.tag = "Answer" /\ e.term = s.term /\ e.read = s.sent /\ s.done < s.sent
              /\ r.out = <<>> /\ r.node.term = s.term /\ r.node.sent = s.sent
              /\ r.node.answers = s.answers \cup {e.from}
              /\ r.node.done = s.done \/ (r.node.done = r.node.sent /\ IsMajority(r.node.answers))
    <3>1. <<p, s.term, s.sent, e.from>> \in still
      BY <2>2, <2>10, <2>16
    <3>. QED  BY <2>5, <2>9, <2>10, <2>11, <2>16, <3>1, RangeIs
  <2>. QED  BY <2>2, <2>13, <2>14, <2>15, <2>16, StepReads DEF r
<1>. QED  BY <1>1, <1>2

THEOREM InvariantHolds == Spec => []Inv
BY InvInit, InvNext, PTL DEF Spec

THEOREM TypesHold == Spec => []TypeOK
BY InvariantHolds, PTL DEF Inv

THEOREM MajoritiesAnswer == Spec => []MajorityWasStillThere
BY InvariantHolds, PTL DEF Inv

THEOREM ReadsEnd == Spec => []EndsWithItsTerm
BY InvariantHolds, PTL DEF Inv
=============================================================================
