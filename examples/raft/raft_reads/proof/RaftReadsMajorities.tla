------------------------- MODULE RaftReadsMajorities -------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* What both proofs about RaftReads use: the assumptions, majorities, and  *)
(* what one event does to a server.                                        *)
(***************************************************************************)
EXTENDS RaftReadsConstants, FiniteSetTheorems, TLAPS

LEMMA ServersAreFinite == IsFiniteSet(Server) /\ Cardinality(Server) = N
BY FS_Interval, Constants DEF Server

LEMMA SomeServers ==
  ASSUME NEW A \in SUBSET Server
  PROVE  IsFiniteSet(A) /\ Cardinality(A) \in Nat /\ Cardinality(A) <= N
BY ServersAreFinite, FS_Subset, FS_CardinalityType

\* Two majorities share a server.
LEMMA MajoritiesMeet ==
  ASSUME NEW A \in SUBSET Server, NEW B \in SUBSET Server, IsMajority(A), IsMajority(B)
  PROVE  \E q \in A : q \in B
<1>1. Cardinality(A \cup B) = Cardinality(A) + Cardinality(B) - Cardinality(A \cap B)
  BY SomeServers, FS_Union
<1>2. Cardinality(A \cup B) <= N /\ Cardinality(A \cap B) \in Nat
  BY SomeServers
<1>3. Cardinality(A \cap B) # 0
  BY <1>1, <1>2, SomeServers, Constants DEF IsMajority
<1>4. A \cap B # {}
  BY <1>3, FS_EmptySet
<1>. QED  BY <1>4

LEMMA MoreIsMajority ==
  ASSUME NEW A \in SUBSET Server, NEW B \in SUBSET Server, A \subseteq B, IsMajority(A)
  PROVE  IsMajority(B)
<1>1. Cardinality(A) <= Cardinality(B)
  BY SomeServers, FS_Subset
<1>. QED  BY <1>1, SomeServers, Constants DEF IsMajority

\* Every server and message keeps its type.
LEMMA StepTypes ==
  ASSUME NEW s \in Node, NEW e \in Event
  PROVE  /\ Step(s, e).node \in Node
         /\ Step(s, e).node.me = s.me
         /\ \A i \in DOMAIN Step(s, e).out : Step(s, e).out[i] \in Message
<1>. DEFINE r == Step(s, e)
<1>0. /\ s.me \in Server /\ s.term \in Term /\ s.ready \in Index /\ s.sent \in Read /\ s.done \in
           Read
      /\ s.index \in Index /\ s.answers \in SUBSET Server
      /\ 0 \in Term /\ 0 \in Index /\ 0 \in Read /\ Buggy = FALSE
  BY Constants DEF Node, Term, Index, Read
<1>1. CASE e.tag = "Raft"
  <2>1. e.term \in Term /\ e.ready \in Index
    BY <1>1 DEF Event, LocalEvent, Message
  <2>2. \/ r.node = [s EXCEPT !.ready = e.ready]
        \/ r.node = [s EXCEPT !.term = e.term, !.ready = e.ready, !.sent = 0, !.done = 0,
                              !.index = 0, !.answers = {}]
    BY <1>1 DEF Step, Quiet
  <2>3. r.out = <<>>
    BY <1>1 DEF Step, Quiet
  <2>. HIDE DEF r
  <2>5. r.node \in Node /\ r.node.me = s.me
    BY <1>0, <2>1, <2>2 DEF Node
  <2>. QED  BY <2>3, <2>5 DEF r
<1>2. CASE e.tag = "Ask"
  <2>1. CASE s.term > 0 /\ s.ready > 0 /\ s.sent = s.done /\ s.sent < MaxRead
    <3>1. s.sent + 1 \in Read /\ {s.me} \in SUBSET Server
      BY <1>0, <2>1, Constants DEF Read
    <3>2. \A i \in 1..(N - 1) : Other(s.me, i) \in Server
      BY <1>0, Constants DEF Other, Server
    <3>3. /\ r.node = Confirm([s EXCEPT !.sent = @ + 1, !.index = s.ready, !.answers = {s.me}])
          /\ r.out = [i \in 1..(N - 1) |->
                        [tag |-> "Check", to |-> Other(s.me, i), from |-> s.me,
                         term |-> s.term, read |-> s.sent + 1]]
      BY <1>2, <2>1 DEF Step
    <3>4. r.node \in Node /\ r.node.me = s.me
      BY <1>0, <3>1, <3>3 DEF Confirm, Node
    <3>5. \A i \in DOMAIN r.out : r.out[i] \in Message
      BY <1>0, <3>1, <3>2, <3>3 DEF Message
    <3>. QED  BY <3>4, <3>5
  <2>2. CASE ~ (s.term > 0 /\ s.ready > 0 /\ s.sent = s.done /\ s.sent < MaxRead)
    <3>1. r.node = s /\ r.out = <<>>
      BY <1>2, <2>2 DEF Step, Quiet
    <3>. QED  BY <3>1
  <2>. QED  BY <2>1, <2>2
<1>3. CASE e.tag = "Check"
  <2>1. e.from \in Server /\ e.read \in Read
    BY <1>3 DEF Event, LocalEvent, Message
  <2>. DEFINE m == [tag |-> "Answer", to |-> e.from, from |-> s.me, term |-> s.term,
         read |-> e.read]
  <2>2. r.node = s /\ (r.out = <<>> \/ r.out = <<m>>)
    BY <1>3 DEF Step, Quiet, Send
  <2>3. m \in Message
    BY <1>0, <2>1 DEF Message
  <2>. HIDE DEF r, m
  <2>4. \A i \in DOMAIN r.out : r.out[i] \in Message
    BY <2>2, <2>3
  <2>. QED  BY <2>2, <2>4 DEF r
<1>4. CASE e.tag = "Answer"
  <2>1. e.from \in Server
    BY <1>4 DEF Event, LocalEvent, Message
  <2>2. /\ r.out = <<>>
        /\ \/ r.node = s
           \/ r.node = Confirm([s EXCEPT !.answers = @ \cup {e.from}])
    BY <1>4 DEF Step, Quiet
  <2>3. /\ Confirm([s EXCEPT !.answers = @ \cup {e.from}]) \in Node
        /\ Confirm([s EXCEPT !.answers = @ \cup {e.from}]).me = s.me
    BY <1>0, <2>1 DEF Confirm, Node
  <2>. HIDE DEF r
  <2>. QED  BY <2>2, <2>3 DEF r
<1>5. CASE e.tag = "Restart"
  <2>1. r.node = InitNode(s.me) /\ r.out = <<>>
    BY <1>5 DEF Step, Quiet
  <2>2. InitNode(s.me) \in Node /\ InitNode(s.me).me = s.me
    BY <1>0 DEF InitNode, Node
  <2>. HIDE DEF r
  <2>. QED  BY <2>1, <2>2 DEF r
<1>. QED  BY <1>1, <1>2, <1>3, <1>4, <1>5 DEF Event, LocalEvent, Message

\* What an event does to a server's reads.
LEMMA StepReads ==
  ASSUME NEW s \in Node, NEW e \in Event
  PROVE  LET r == Step(s, e)
         IN  \/ \* No read begins or is confirmed, and no message is sent.
                /\ r.out = <<>> /\ r.node.done <= s.done
                /\ \/ r.node = s
                   \/ e.tag = "Raft" /\ e.term = s.term /\ e.ready > 0 /\ r.node =
                        [s EXCEPT !.ready = e.ready]
                   \/ /\ e.tag = "Raft" /\ ~ (e.term = s.term /\ e.ready > 0)
                      /\ r.node = [s EXCEPT !.term = e.term, !.ready = e.ready, !.sent = 0,
                           !.done = 0,
                                          !.index = 0, !.answers = {}]
                   \/ e.tag = "Restart" /\ r.node = InitNode(s.me)
             \/ \* A read begins.
                /\ e.tag = "Ask" /\ s.term > 0 /\ s.ready > 0 /\ s.sent = s.done
                /\ r.node.term = s.term /\ r.node.ready = s.ready /\ r.node.sent = s.sent + 1
                /\ r.node.index = s.ready /\ r.node.answers = {s.me}
                /\ r.node.done = s.done \/ (r.node.done = r.node.sent /\ IsMajority(r.node.answers))
                /\ \A i \in DOMAIN r.out :
                     /\ r.out[i].tag = "Check" /\ r.out[i].from = s.me
                     /\ r.out[i].term = s.term /\ r.out[i].read = s.sent + 1
             \/ \* An answer is sent.
                /\ e.tag = "Check" /\ e.term = s.term /\ r.node = s
                /\ r.out = <<[tag |-> "Answer", to |-> e.from, from |-> s.me,
                              term |-> s.term, read |-> e.read]>>
             \/ \* An answer is counted.
                /\ e.tag = "Answer" /\ e.term = s.term /\ e.read = s.sent /\ s.done < s.sent
                /\ r.out = <<>> /\ r.node.term = s.term /\ r.node.ready = s.ready
                /\ r.node.sent = s.sent /\ r.node.index = s.index
                /\ r.node.answers = s.answers \cup {e.from}
                /\ r.node.done = s.done \/ (r.node.done = r.node.sent /\ IsMajority(r.node.answers))
<1>0. /\ s.sent \in Nat /\ s.done \in Nat /\ Buggy = FALSE
      /\ InitNode(s.me).done = 0
  BY Constants DEF Node, Read, InitNode
<1>. DEFINE r == Step(s, e)
<1>1. CASE e.tag = "Raft"
  <2>1. /\ r.out = <<>>
        /\ \/ e.term = s.term /\ e.ready > 0 /\ r.node = [s EXCEPT !.ready = e.ready]
           \/ /\ ~ (e.term = s.term /\ e.ready > 0)
              /\ r.node = [s EXCEPT !.term = e.term, !.ready = e.ready, !.sent = 0, !.done = 0,
                                  !.index = 0, !.answers = {}]
    BY <1>1 DEF Step, Quiet
  <2>2. /\ [s EXCEPT !.ready = e.ready].done = s.done
        /\ [s EXCEPT !.term = e.term, !.ready = e.ready, !.sent = 0, !.done = 0,
                     !.index = 0, !.answers = {}].done = 0
    BY DEF Node
  <2>. HIDE DEF r
  <2>3. r.node.done <= s.done
    BY <1>0, <2>1, <2>2
  <2>. QED  BY <1>1, <2>1, <2>3 DEF r
<1>2. CASE e.tag = "Ask"
  <2>1. CASE s.term > 0 /\ s.ready > 0 /\ s.sent = s.done /\ s.sent < MaxRead
    <3>. DEFINE a == [s EXCEPT !.sent = @ + 1, !.index = s.ready, !.answers = {s.me}]
    <3>1. /\ r.node = Confirm(a)
          /\ r.out = [i \in 1..(N - 1) |->
                        [tag |-> "Check", to |-> Other(s.me, i), from |-> s.me,
                         term |-> s.term, read |-> s.sent + 1]]
      BY <1>2, <2>1 DEF Step
    <3>2. /\ a.term = s.term /\ a.ready = s.ready /\ a.sent = s.sent + 1 /\ a.index = s.ready
          /\ a.answers = {s.me} /\ a.done = s.done /\ a \in [DOMAIN s -> {a[x] : x \in DOMAIN s}]
      BY DEF Node
    <3>3. /\ Confirm(a).term = a.term /\ Confirm(a).ready = a.ready /\ Confirm(a).sent = a.sent
          /\ Confirm(a).index = a.index /\ Confirm(a).answers = a.answers
          /\ Confirm(a).done = a.done \/ (Confirm(a).done = a.sent /\ IsMajority(a.answers))
      BY <1>0 DEF Confirm, Node
    <3>4. \A i \in DOMAIN r.out :
            /\ r.out[i].tag = "Check" /\ r.out[i].from = s.me
            /\ r.out[i].term = s.term /\ r.out[i].read = s.sent + 1
      BY <3>1
    <3>. HIDE DEF r, a
    <3>. QED  BY <1>2, <2>1, <3>1, <3>2, <3>3, <3>4 DEF r
  <2>2. CASE ~ (s.term > 0 /\ s.ready > 0 /\ s.sent = s.done /\ s.sent < MaxRead)
    <3>1. r.node = s /\ r.out = <<>>
      BY <1>2, <2>2 DEF Step, Quiet
    <3>. QED  BY <1>0, <3>1
  <2>. QED  BY <2>1, <2>2
<1>3. CASE e.tag = "Check"
  <2>1. CASE e.term = s.term
    BY <1>3, <2>1 DEF Step, Send
  <2>2. CASE e.term # s.term
    <3>1. r.node = s /\ r.out = <<>>
      BY <1>3, <2>2 DEF Step, Quiet
    <3>. QED  BY <1>0, <3>1
  <2>. QED  BY <2>1, <2>2
<1>4. CASE e.tag = "Answer"
  BY <1>0, <1>4 DEF Step, Quiet, Confirm, Node
<1>5. CASE e.tag = "Restart"
  BY <1>0, <1>5 DEF Step, Quiet
<1>. QED  BY <1>1, <1>2, <1>3, <1>4, <1>5 DEF Event, LocalEvent, Message
=============================================================================
