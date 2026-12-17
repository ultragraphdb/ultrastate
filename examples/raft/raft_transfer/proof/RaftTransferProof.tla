-------------------------- MODULE RaftTransferProof --------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The claims of RaftTransferCluster hold in every state, for every number *)
(* of servers and every largest term.                                      *)
(***************************************************************************)
EXTENDS RaftTransferConstants, TLAPS

\* A message to stand speaks of a server that held the leader's log.
Inv == /\ TypeOK
       /\ \A p \in Server : nodes[p].me = p
       /\ EndsWithItsTerm
       /\ StandsWhenReady
       /\ \A m \in net : <<m.term, m.to>> \in held

LEMMA RangeIs ==
  Range(<<>>) = {} /\ \A x : Range(<<x>>) = {x}
BY DEF Range

LEMMA InvInit == Init => Inv
BY Constants DEF Init, Inv, TypeOK, EndsWithItsTerm, StandsWhenReady, InitNode, Node, Term, Server,
   Nil

LEMMA InvNext == Inv /\ [Next]_vars => Inv'
<1>1. CASE UNCHANGED vars
  BY <1>1 DEF vars, Inv, TypeOK, EndsWithItsTerm, StandsWhenReady
<1>2. ASSUME Inv, Next PROVE Inv'
  <2>a. PICK p \in Server : \E e : (e \in LocalEvent \/ (e \in net /\ e.to = p)) /\ Take(p, e)
    BY <1>2 DEF Next
  <2>1. PICK e : (e \in LocalEvent \/ (e \in net /\ e.to = p)) /\ Take(p, e)
    BY <2>a
  <2>. DEFINE s == nodes[p]
              r == Step(s, e)
  <2>2. /\ s \in Node /\ s.me = p /\ nodes \in [Server -> Node] /\ net \subseteq Message
        /\ begun \subseteq Term \X Server \X Server /\ held \subseteq Term \X Server
        /\ e \in LocalEvent \/ (e \in Message /\ e \in net /\ e.to = p)
    BY <1>2, <2>1 DEF Inv, TypeOK
  <2>3. /\ nodes' = [nodes EXCEPT ![p] = r.node]
        /\ net' = net \cup Range(r.out)
    BY <2>1 DEF Take
  \* It is enough to look at the server that takes the step and at what it sends.
  <2>4. ASSUME r.node \in Node, r.node.me = p,
               begun \subseteq begun', held \subseteq held',
               begun' \subseteq Term \X Server \X Server, held' \subseteq Term \X Server,
               r.node.target # Nil =>
                 r.node.leads /\ <<r.node.term, p, r.node.target>> \in begun',
               r.node.stand => <<r.node.term, p>> \in held',
               \A m \in Range(r.out) : m \in Message /\ <<m.term, m.to>> \in held'
        PROVE  Inv'
    <3>. HIDE DEF r
    <3>1. TypeOK'
      BY <2>2, <2>3, <2>4 DEF TypeOK
    <3>2. \A q \in Server : nodes'[q] = IF q = p THEN r.node ELSE nodes[q]
      BY <2>2, <2>3
    <3>3. (\A q \in Server : nodes[q].me = q) /\ EndsWithItsTerm /\ StandsWhenReady
          /\ \A m \in net : <<m.term, m.to>> \in held
      BY <1>2 DEF Inv
    <3>4. (\A q \in Server : nodes[q].me = q)'
      BY <2>4, <3>2, <3>3
    <3>5. EndsWithItsTerm'
      BY <2>4, <3>2, <3>3 DEF EndsWithItsTerm
    <3>6. StandsWhenReady'
      BY <2>4, <3>2, <3>3 DEF StandsWhenReady
    <3>7. (\A m \in net : <<m.term, m.to>> \in held)'
      BY <2>3, <2>4, <3>3
    <3>. QED  BY <3>1, <3>4, <3>5, <3>6, <3>7 DEF Inv
  <2>5. /\ s.target # Nil => s.leads /\ <<s.term, p, s.target>> \in begun
        /\ s.stand => <<s.term, p>> \in held
    BY <1>2, <2>2 DEF Inv, EndsWithItsTerm, StandsWhenReady
  <2>6. InitNode(p) \in Node /\ InitNode(p).me = p /\ InitNode(p).target = Nil /\
          ~ InitNode(p).stand
    BY <2>2, Constants DEF InitNode, Node, Term
  <2>7. CASE e.tag = "Raft"
    <3>1. e \in LocalEvent /\ begun' = begun /\ held' = held /\ e.term \in Term /\ e.leads \in
            BOOLEAN
      BY <2>1, <2>2, <2>7 DEF LocalEvent, Message, Take
    <3>2. r.out = <<>> /\ (r.node = s \/ r.node = [s EXCEPT !.term = e.term, !.leads = e.leads,
                                                            !.stand = FALSE, !.target = Nil])
      BY <2>7, Constants DEF Step, Quiet
    <3>. HIDE DEF r
    <3>. QED  BY <2>2, <2>4, <2>5, <3>1, <3>2, RangeIs DEF Node
  <2>8. CASE e.tag = "Transfer"
    <3>1. e \in LocalEvent /\ held' = held /\ e.server \in Server
          /\ begun' = IF r.node.target # s.target THEN begun \cup
               {<<r.node.term, p, r.node.target>>}
                      ELSE begun
      BY <2>1, <2>2, <2>8 DEF LocalEvent, Message, Take
    <3>2. /\ r.out = <<>>
          /\ \/ r.node = s
             \/ s.leads /\ s.target = Nil /\ r.node = [s EXCEPT !.target = e.server]
      BY <2>8 DEF Step, Quiet
    <3>. HIDE DEF r
    <3>3. CASE r.node = s
      BY <2>2, <2>4, <2>5, <3>1, <3>2, <3>3, RangeIs
    <3>4. CASE s.leads /\ s.target = Nil /\ r.node = [s EXCEPT !.target = e.server]
      <4>1. /\ r.node \in Node /\ r.node.me = p /\ r.node.leads /\ r.node.target = e.server
            /\ r.node.term = s.term /\ r.node.stand = s.stand /\ s.term \in Term /\ e.server # Nil
        BY <2>2, <3>1, <3>4 DEF Node, Nil, Server
      <4>. QED  BY <2>2, <2>4, <2>5, <3>1, <3>2, <3>4, <4>1, RangeIs
    <3>. QED  BY <3>2, <3>3, <3>4
  <2>9. CASE e.tag = "Holds"
    <3>1. e \in LocalEvent /\ begun' = begun /\ e.server \in Server
          /\ held' = IF e.server = s.target THEN held \cup {<<s.term, e.server>>} ELSE held
      BY <2>1, <2>2, <2>9 DEF LocalEvent, Message, Take
    <3>. DEFINE m == [tag |-> "TimeoutNow", to |-> e.server, term |-> s.term]
    <3>2. /\ r.node = s
          /\ r.out = <<>> \/ (s.target = e.server /\ r.out = <<m>>)
      BY <2>9 DEF Step, Quiet, Send
    <3>3. m \in Message /\ s.term \in Term /\ m.term = s.term /\ m.to = e.server
      BY <2>2, <3>1 DEF Message, Node
    <3>. HIDE DEF r, m
    <3>. QED  BY <2>2, <2>4, <2>5, <3>1, <3>2, <3>3, RangeIs
  <2>10. CASE e.tag = "Abort"
    <3>1. begun' = begun /\ held' = held
      BY <2>1, <2>10 DEF Take
    <3>2. r.out = <<>> /\ r.node = [s EXCEPT !.target = Nil]
      BY <2>10 DEF Step, Quiet
    <3>. HIDE DEF r
    <3>. QED  BY <2>2, <2>4, <2>5, <3>1, <3>2, RangeIs DEF Node
  <2>11. CASE e.tag = "TimeoutNow"
    <3>1. begun' = begun /\ held' = held /\ e \in net /\ <<e.term, e.to>> \in held /\ e.to = p
      BY <1>2, <2>1, <2>2, <2>11 DEF Take, LocalEvent, Inv
    <3>2. r.out = <<>> /\ (r.node = s \/ (e.term = s.term /\ r.node = [s EXCEPT !.stand = TRUE]))
      BY <2>11 DEF Step, Quiet
    <3>. HIDE DEF r
    <3>. QED  BY <2>2, <2>4, <2>5, <3>1, <3>2, RangeIs DEF Node
  <2>12. CASE e.tag = "Restart"
    <3>1. begun' = begun /\ held' = held
      BY <2>1, <2>12 DEF Take
    <3>2. r.out = <<>> /\ r.node = InitNode(p)
      BY <2>2, <2>12 DEF Step, Quiet
    <3>. HIDE DEF r
    <3>. QED  BY <2>2, <2>4, <2>6, <3>1, <3>2, RangeIs
  <2>. QED  BY <2>2, <2>7, <2>8, <2>9, <2>10, <2>11, <2>12 DEF LocalEvent, Message
<1>. QED  BY <1>1, <1>2

THEOREM InvariantHolds == Spec => []Inv
BY InvInit, InvNext, PTL DEF Spec

THEOREM TypesHold == Spec => []TypeOK
BY InvariantHolds, PTL DEF Inv

THEOREM TransfersEnd == Spec => []EndsWithItsTerm
BY InvariantHolds, PTL DEF Inv

THEOREM TargetsAreReady == Spec => []StandsWhenReady
BY InvariantHolds, PTL DEF Inv
=============================================================================
