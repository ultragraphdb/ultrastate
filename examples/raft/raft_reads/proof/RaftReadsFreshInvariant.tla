----------------------- MODULE RaftReadsFreshInvariant -----------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The invariant that shows why a confirmed read is fresh, and that it     *)
(* holds at the beginning and when Raft reports.                           *)
(*                                                                         *)
(* If another leader had committed more when the read began, a majority    *)
(* had reached a later term by then. None of these servers answers the     *)
(* read any more. A majority of answers would share a server with them.    *)
(***************************************************************************)
EXTENDS RaftReadsFresh, RaftReadsMajorities

\* Server q answered read n of term t: the messages ms say so.
Answered(ms, q, t, n) == \E m \in ms : m.tag = "Answer" /\ m.from = q /\ m.term = t /\ m.read = n

\* The servers that left term t without an answer to its read n; ts holds their
\* terms.
Gone(ts, ms, t, n) == {q \in Server : ts[q] > t /\ ~ Answered(ms, q, t, n)}

\* A server is in the term of its Raft, or has restarted and not heard of it.
Nodes == \A p \in Server : /\ nodes[p].me = p
                           /\ nodes[p].term = terms[p] \/ nodes[p] = InitNode(p)

Leaders ==
  /\ \A p \in Server : nodes[p].ready > 0 =>
       /\ <<nodes[p].term, nodes[p].ready>> \in commits
       /\ \A c \in commits : c[1] <= nodes[p].term => c[2] <= nodes[p].ready
  /\ \A p, q \in Server :
       nodes[p].ready > 0 /\ nodes[q].ready > 0 /\ nodes[p].term = nodes[q].term => p = q
  /\ \A c \in commits : IsMajority({q \in Server : terms[q] >= c[1]})

Reads ==
  /\ \A b \in asked :
       /\ b[1] > 0 /\ \E c \in commits : c[1] = b[1]
       /\ \A p \in Server : nodes[p].ready > 0 /\ nodes[p].term = b[1] => b[2] <= nodes[p].sent
  /\ \A m \in net : m.term > 0 /\ \E b \in asked : b[1] = m.term /\ b[2] = m.read
  /\ \A p \in Server : nodes[p].sent > 0 =>
       /\ nodes[p].ready > 0 /\ nodes[p].term > 0
       /\ \E b \in asked : b[1] = nodes[p].term /\ b[2] = nodes[p].sent

Answers ==
  \A p \in Server :
    /\ \A q \in nodes[p].answers : q = p \/ Answered(net, q, nodes[p].term, nodes[p].sent)
    /\ nodes[p].sent > 0 => \A b \in asked :
         b[1] = nodes[p].term /\ b[2] = nodes[p].sent =>
           b[3] <= nodes[p].index \/ IsMajority(Gone(terms, net, nodes[p].term, nodes[p].sent))

Inv == TypeOK /\ Nodes /\ Leaders /\ Reads /\ Answers /\ ReadsAreFresh

LEMMA RangeIs ==
  Range(<<>>) = {} /\ \A x : Range(<<x>>) = {x}
BY DEF Range

LEMMA Numbers ==
  /\ \A t \in Term : t \in Nat /\ t <= MaxTerm
  /\ \A i \in Index : i \in Nat /\ i <= MaxIndex
  /\ \A n \in Read : n \in Nat /\ n <= MaxRead
  /\ 0 \in Term /\ 0 \in Index /\ 0 \in Read
BY Constants DEF Term, Index, Read

LEMMA InitNodeIs ==
  ASSUME NEW p \in Server
  PROVE  /\ InitNode(p) \in Node /\ InitNode(p).me = p /\ InitNode(p).term = 0
         /\ InitNode(p).ready = 0 /\ InitNode(p).sent = 0 /\ InitNode(p).done = 0
         /\ InitNode(p).answers = {}
BY Numbers DEF InitNode, Node

\* What the types say of one server, message or record.
LEMMA TypesSay ==
  ASSUME TypeOK
  PROVE  /\ \A p \in Server : /\ nodes[p] \in Node /\ terms[p] \in Nat /\ nodes[p].term \in Nat
                              /\ nodes[p].ready \in Nat /\ nodes[p].sent \in Nat /\
                                   nodes[p].done \in Nat
                              /\ nodes[p].index \in Nat /\ nodes[p].answers \in SUBSET Server
         /\ \A c \in commits : c[1] \in Nat /\ c[2] \in Nat
         /\ \A b \in asked : b[1] \in Nat /\ b[2] \in Nat /\ b[3] \in Nat
         /\ \A m \in net : m \in Message /\ m.term \in Nat /\ m.from \in Server /\ m.to \in Server
                           /\ m.read \in Nat
BY Numbers DEF TypeOK, Node, Message

LEMMA InvInit == Init => Inv
<1>. SUFFICES ASSUME Init PROVE Inv
  OBVIOUS
<1>1. TypeOK
  BY InitNodeIs, Numbers DEF Init, TypeOK
<1>. QED  BY <1>1, InitNodeIs DEF Init, Inv, Nodes, Leaders, Reads, Answers, ReadsAreFresh

\* Who left a term without an answer stays so.
LEMMA GoneStay ==
  ASSUME TypeOK, TypeOK', net \subseteq net', \A q \in Server : terms'[q] >= terms[q],
         \A m \in net' : m \in net \/ m.tag # "Answer" \/ terms[m.from] = m.term,
         NEW t \in Nat, NEW n, IsMajority(Gone(terms, net, t, n))
  PROVE  IsMajority(Gone(terms', net', t, n))
<1>1. Gone(terms, net, t, n) \subseteq Gone(terms', net', t, n)
  <2>. SUFFICES ASSUME NEW q \in Server, terms[q] > t, ~ Answered(net, q, t, n)
                PROVE  terms'[q] > t /\ ~ Answered(net', q, t, n)
    BY DEF Gone
  <2>1. terms[q] \in Nat /\ terms'[q] \in Nat
    BY Numbers DEF TypeOK
  <2>. QED  BY <2>1 DEF Answered
<1>. QED  BY <1>1, MoreIsMajority DEF Gone

-----------------------------------------------------------------------------
\* Raft reports a term and an index.
LEMMA InvReport ==
  ASSUME Inv, NEW p \in Server, NEW t \in Term, NEW i \in Index, Report(p, t, i)
  PROVE  Inv'
<1>. DEFINE s == nodes[p]
            e == [tag |-> "Raft", term |-> t, ready |-> i]
            r == Step(s, e)
<1>1. /\ Promised(p, t, i) /\ Take(p, r)
      /\ terms' = [terms EXCEPT ![p] = t]
      /\ commits' = IF i > 0 THEN commits \cup {<<t, i>>} ELSE commits
  BY DEF Report
<1>2. /\ TypeOK /\ Nodes /\ Leaders /\ Reads /\ Answers /\ ReadsAreFresh
      /\ t \in Nat /\ i \in Nat /\ s \in Node /\ s.me = p
  BY Numbers, TypesSay DEF Inv, Nodes
<1>3. /\ r.out = <<>>
      /\ \/ t = s.term /\ i > 0 /\ r.node = [s EXCEPT !.ready = i]
         \/ ~ (t = s.term /\ i > 0) /\ r.node = [s EXCEPT !.term = t, !.ready = i, !.sent = 0,
              !.done = 0,
                                                                !.index = 0, !.answers = {}]
  BY <1>2 DEF Step, Quiet
<1>4. /\ r.node \in Node /\ r.node.me = p /\ r.node.term = t /\ r.node.ready = i
      /\ \/ /\ t = s.term /\ i > 0 /\ r.node.sent = s.sent /\ r.node.done = s.done
            /\ r.node.index = s.index /\ r.node.answers = s.answers
         \/ ~ (t = s.term /\ i > 0) /\ r.node.sent = 0 /\ r.node.done = 0 /\ r.node.answers = {}
  BY <1>2, <1>3, InitNodeIs DEF Node
<1>. HIDE DEF r
<1>5. /\ \A q \in Server : nodes'[q] = IF q = p THEN r.node ELSE nodes[q]
      /\ net' = net /\ asked' = asked /\ answered' = answered
  <2>1. /\ nodes' = [nodes EXCEPT ![p] = r.node] /\ net' = net \cup Range(r.out)
        /\ asked' = IF r.node.sent > s.sent
                    THEN asked \cup {<<r.node.term, r.node.sent, c[2]>> : c \in commits} ELSE asked
        /\ answered' = IF r.node.done > s.done
                       THEN answered \cup {<<r.node.term, r.node.done, r.node.index>>} ELSE answered
    BY <1>1 DEF Take
  <2>2. s.sent \in Nat /\ s.done \in Nat
    BY <1>2, TypesSay
  <2>3. ~ (r.node.sent > s.sent) /\ ~ (r.node.done > s.done)
    BY <1>4, <2>2
  <2>. QED  BY <1>2, <1>3, <2>1, <2>3, RangeIs DEF TypeOK
<1>6. /\ \A q \in Server : terms'[q] = IF q = p THEN t ELSE terms[q]
      /\ \A q \in Server : terms'[q] >= terms[q] /\ terms[q] \in Nat
      /\ commits \subseteq commits'
  BY <1>1, <1>2, TypesSay DEF TypeOK, Promised
<1>7. TypeOK'
  BY <1>1, <1>2, <1>4, <1>5 DEF TypeOK, Take
<1>8. Nodes'
  BY <1>2, <1>4, <1>5, <1>6 DEF Nodes
\* Where term t has a commit already, p has led it all along.
<1>9. i > 0 => \A c \in commits : c[1] = t => s.term = t /\ s.ready > 0
  BY <1>1 DEF Promised
<1>10. ASSUME NEW q \in Server, q # p, nodes[q].ready > 0, i > 0 PROVE nodes[q].term # t
  BY <1>2, <1>9, <1>10 DEF Leaders
<1>11. Leaders'
  <2>1. ASSUME NEW q \in Server, nodes'[q].ready > 0
        PROVE  /\ <<nodes'[q].term, nodes'[q].ready>> \in commits'
               /\ \A c \in commits' : c[1] <= nodes'[q].term => c[2] <= nodes'[q].ready
    <3>1. CASE q = p
      BY <1>1, <1>2, <1>4, <1>5, <2>1, <3>1, TypesSay DEF Promised
    <3>2. CASE q # p
      <4>1. /\ nodes'[q] = nodes[q] /\ <<nodes[q].term, nodes[q].ready>> \in commits
            /\ \A c \in commits : c[1] <= nodes[q].term => c[2] <= nodes[q].ready
        BY <1>2, <1>5, <2>1, <3>2 DEF Leaders
      <4>2. i > 0 /\ t <= nodes[q].term => i <= nodes[q].ready
        BY <1>1, <1>2, <1>10, <2>1, <3>2, <4>1, TypesSay DEF Promised
      <4>. QED  BY <1>1, <4>1, <4>2
    <3>. QED  BY <3>1, <3>2
  <2>2. ASSUME NEW q \in Server, NEW x \in Server, nodes'[q].ready > 0, nodes'[x].ready > 0,
               nodes'[q].term = nodes'[x].term
        PROVE  q = x
    BY <1>2, <1>4, <1>5, <1>10, <2>2 DEF Leaders
  <2>3. ASSUME NEW c \in commits' PROVE IsMajority({q \in Server : terms'[q] >= c[1]})
    <3>1. CASE c \in commits
      <4>1. IsMajority({q \in Server : terms[q] >= c[1]})
        BY <1>2, <3>1 DEF Leaders
      <4>2. {q \in Server : terms[q] >= c[1]} \subseteq {q \in Server : terms'[q] >= c[1]}
        BY <1>2, <1>6, <3>1, TypesSay
      <4>. QED  BY <4>1, <4>2, MoreIsMajority
    <3>2. CASE c \notin commits
      <4>1. i > 0 /\ c[1] = t
        BY <1>1, <2>3, <3>2
      <4>2. IsMajority({q \in Server : q = p \/ terms[q] >= t})
        BY <1>1, <4>1 DEF Promised
      <4>3. {q \in Server : q = p \/ terms[q] >= t} \subseteq {q \in Server : terms'[q] >= t}
        BY <1>2, <1>6
      <4>. QED  BY <4>1, <4>2, <4>3, MoreIsMajority
    <3>. QED  BY <3>1, <3>2
  <2>. QED  BY <2>1, <2>2, <2>3 DEF Leaders
<1>12. Reads'
  <2>1. ASSUME NEW b \in asked'
        PROVE  /\ b[1] > 0 /\ \E c \in commits' : c[1] = b[1]
               /\ \A q \in Server : nodes'[q].ready > 0 /\ nodes'[q].term = b[1] =>
                    b[2] <= nodes'[q].sent
    <3>1. /\ b \in asked /\ b[1] > 0 /\ \E c \in commits : c[1] = b[1]
          /\ \A q \in Server : nodes[q].ready > 0 /\ nodes[q].term = b[1] => b[2] <= nodes[q].sent
      BY <1>2, <1>5, <2>1 DEF Reads
    <3>. QED  BY <1>4, <1>5, <1>6, <1>9, <3>1
  <2>2. \A m \in net' : m.term > 0 /\ \E b \in asked' : b[1] = m.term /\ b[2] = m.read
    BY <1>2, <1>5 DEF Reads
  <2>3. ASSUME NEW q \in Server, nodes'[q].sent > 0
        PROVE  /\ nodes'[q].ready > 0 /\ nodes'[q].term > 0
               /\ \E b \in asked' : b[1] = nodes'[q].term /\ b[2] = nodes'[q].sent
    BY <1>2, <1>4, <1>5, <2>3 DEF Reads
  <2>. QED  BY <2>1, <2>2, <2>3 DEF Reads
<1>13. Answers'
  <2>. SUFFICES ASSUME NEW q \in Server
                PROVE  /\ \A x \in nodes'[q].answers : x = q \/
                            Answered(net', x, nodes'[q].term, nodes'[q].sent)
                       /\ nodes'[q].sent > 0 => \A b \in asked' :
                            b[1] = nodes'[q].term /\ b[2] = nodes'[q].sent =>
                              b[3] <= nodes'[q].index \/
                                IsMajority(Gone(terms', net', nodes'[q].term, nodes'[q].sent))
    BY DEF Answers, Gone, Answered
  <2>1. \/ /\ nodes'[q].term = nodes[q].term /\ nodes'[q].sent = nodes[q].sent
           /\ nodes'[q].index = nodes[q].index /\ nodes'[q].answers = nodes[q].answers
        \/ nodes'[q].sent = 0 /\ nodes'[q].answers = {}
    BY <1>4, <1>5
  <2>2. /\ \A x \in nodes[q].answers : x = q \/ Answered(net, x, nodes[q].term, nodes[q].sent)
        /\ nodes[q].sent > 0 => \A b \in asked :
             b[1] = nodes[q].term /\ b[2] = nodes[q].sent =>
               b[3] <= nodes[q].index \/ IsMajority(Gone(terms, net, nodes[q].term, nodes[q].sent))
    BY <1>2 DEF Answers
  <2>3. \A x, u, n : Answered(net, x, u, n) => Answered(net', x, u, n)
    BY <1>5 DEF Answered
  <2>4. \A u \in Nat : \A n : IsMajority(Gone(terms, net, u, n)) =>
          IsMajority(Gone(terms', net', u, n))
    BY <1>2, <1>5, <1>6, <1>7, GoneStay
  <2>5. nodes[q].term \in Nat
    BY <1>2, TypesSay
  <2>. QED  BY <1>5, <2>1, <2>2, <2>3, <2>4, <2>5
<1>14. ReadsAreFresh'
  BY <1>2, <1>5 DEF ReadsAreFresh
<1>. QED  BY <1>7, <1>8, <1>11, <1>12, <1>13, <1>14 DEF Inv
=============================================================================
