------------------------- MODULE RaftReadsFreshProof -------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A confirmed read is fresh, beside any Raft that keeps its promises, for *)
(* every number of servers and every largest term, index and number of     *)
(* reads.                                                                  *)
(***************************************************************************)
EXTENDS RaftReadsFreshInvariant

\* Leaders holds on while no server gains leadership and Raft reports nothing.
LEMMA LeadersStay ==
  ASSUME Leaders, commits' = commits, terms' = terms,
         \A q \in Server : nodes'[q].ready > 0 =>
           nodes[q].ready > 0 /\ nodes'[q].ready = nodes[q].ready /\ nodes'[q].term = nodes[q].term
  PROVE  Leaders'
<1>1. ASSUME NEW q \in Server, nodes'[q].ready > 0
      PROVE  /\ <<nodes'[q].term, nodes'[q].ready>> \in commits'
             /\ \A c \in commits' : c[1] <= nodes'[q].term => c[2] <= nodes'[q].ready
  BY <1>1 DEF Leaders
<1>2. ASSUME NEW q \in Server, NEW x \in Server, nodes'[q].ready > 0, nodes'[x].ready > 0,
             nodes'[q].term = nodes'[x].term
      PROVE  q = x
  BY <1>2 DEF Leaders
<1>3. \A c \in commits' : IsMajority({q \in Server : terms'[q] >= c[1]})
  BY DEF Leaders
<1>. QED  BY <1>1, <1>2, <1>3 DEF Leaders

\* A majority that answered leaves no room for a later leader's commit.
LEMMA ConfirmedIsFresh ==
  ASSUME TypeOK, NEW p \in Server, NEW t \in Nat, NEW n, terms[p] = t,
         NEW A \in SUBSET Server, IsMajority(A), \A q \in A : q = p \/ Answered(net, q, t, n)
  PROVE  ~ IsMajority(Gone(terms, net, t, n))
<1>1. SUFFICES ASSUME IsMajority(Gone(terms, net, t, n)) PROVE FALSE
  OBVIOUS
<1>2. PICK q \in A : q \in Gone(terms, net, t, n)
  BY <1>1, MajoritiesMeet DEF Gone
<1>. QED  BY <1>2 DEF Gone

\* A server takes any other event.
LEMMA InvStep ==
  ASSUME Inv, NEW p \in Server, NEW e \in Event, Take(p, Step(nodes[p], e)), e.tag # "Raft",
         e.tag \in {"Check", "Answer"} => e \in net /\ e.to = p,
         UNCHANGED <<terms, commits>>
  PROVE  Inv'
<1>. DEFINE s == nodes[p]
            r == Step(s, e)
<1>1. /\ TypeOK /\ Nodes /\ Leaders /\ Reads /\ Answers /\ ReadsAreFresh
      /\ s \in Node /\ s.me = p /\ s.term \in Nat /\ s.ready \in Nat /\ s.sent \in Nat /\
           s.done \in Nat
      /\ s.index \in Nat /\ s.answers \in SUBSET Server /\ terms[p] \in Nat
  BY TypesSay DEF Inv, Nodes
<1>2. /\ r.node \in Node /\ r.node.me = p /\ \A m \in Range(r.out) : m \in Message
  BY <1>1, StepTypes DEF Range
<1>3. /\ r.node.term \in Term /\ r.node.ready \in Nat /\ r.node.sent \in Read /\ r.node.done \in
           Read
      /\ r.node.index \in Index /\ r.node.answers \in SUBSET Server
      /\ r.node.sent \in Nat /\ r.node.done \in Nat
  BY <1>2, Numbers DEF Node
<1>. HIDE DEF r
<1>4. /\ \A q \in Server : nodes'[q] = IF q = p THEN r.node ELSE nodes[q]
      /\ net' = net \cup Range(r.out)
      /\ asked' = IF r.node.sent > s.sent
                  THEN asked \cup {<<r.node.term, r.node.sent, c[2]>> : c \in commits} ELSE asked
      /\ answered' = IF r.node.done > s.done
                     THEN answered \cup {<<r.node.term, r.node.done, r.node.index>>} ELSE answered
      /\ terms' = terms /\ commits' = commits
  BY <1>1 DEF Take, TypeOK, r
<1>5. TypeOK'
  <2>1. nodes' \in [Server -> Node] /\ net' \subseteq Message
    BY <1>1, <1>2, <1>4 DEF Take, TypeOK, r
  <2>2. asked' \subseteq Term \X Read \X Index
    BY <1>1, <1>3, <1>4 DEF TypeOK
  <2>3. answered' \subseteq Term \X Read \X Index
    BY <1>1, <1>3, <1>4 DEF TypeOK
  <2>. QED  BY <1>1, <1>4, <2>1, <2>2, <2>3 DEF TypeOK
<1>6. s.term > 0 => terms[p] = s.term
  BY <1>1, InitNodeIs DEF Nodes
<1>7. \A x, u, n : Answered(net, x, u, n) => Answered(net', x, u, n)
  BY <1>4 DEF Answered
\* It is enough to look at the server that takes the event and at what it sends.
<1>8. ASSUME r.node.term = terms[p] \/ r.node = InitNode(p),
             \/ r.node.ready = 0 /\ r.node.sent = 0 /\ r.node.answers = {}
             \/ /\ r.node.term = s.term /\ r.node.ready = s.ready /\ r.node.sent = s.sent
                /\ r.node.index = s.index,
             \A q \in r.node.answers : q = p \/ Answered(net', q, r.node.term, r.node.sent),
             \A m \in Range(r.out) : /\ m.term > 0 /\ terms[m.from] = m.term
                                     /\ \E b \in asked : b[1] = m.term /\ b[2] = m.read,
             r.node.done > s.done =>
               /\ r.node.done = r.node.sent /\ r.node.sent = s.sent
               /\ r.node.term = s.term /\ r.node.index = s.index
               /\ IsMajority(r.node.answers) /\ net' = net
      PROVE  Inv'
  <2>1. asked' = asked
    BY <1>1, <1>3, <1>4, <1>8
  <2>2. Nodes'
    BY <1>1, <1>2, <1>4, <1>8 DEF Nodes
  <2>3. Leaders'
    <3>1. \A q \in Server : nodes'[q].ready > 0 =>
            nodes[q].ready > 0 /\ nodes'[q].ready = nodes[q].ready /\ nodes'[q].term = nodes[q].term
      BY <1>4, <1>8
    <3>. QED  BY <1>1, <1>4, <3>1, LeadersStay
  <2>4. Reads'
    <3>1. \A m \in net' : m.term > 0 /\ \E b \in asked' : b[1] = m.term /\ b[2] = m.read
      BY <1>1, <1>4, <1>8, <2>1 DEF Reads
    <3>. QED  BY <1>1, <1>4, <1>8, <2>1, <3>1 DEF Reads
  <2>5. Answers'
    <3>1. \A u \in Nat : \A n : IsMajority(Gone(terms, net, u, n)) =>
            IsMajority(Gone(terms', net', u, n))
      BY <1>1, <1>4, <1>5, <1>8, TypesSay, GoneStay
    <3>. SUFFICES ASSUME NEW q \in Server
                  PROVE  /\ \A x \in nodes'[q].answers : x = q \/
                              Answered(net', x, nodes'[q].term, nodes'[q].sent)
                         /\ nodes'[q].sent > 0 => \A b \in asked' :
                              b[1] = nodes'[q].term /\ b[2] = nodes'[q].sent =>
                                b[3] <= nodes'[q].index \/
                                  IsMajority(Gone(terms', net', nodes'[q].term, nodes'[q].sent))
      BY DEF Answers, Gone, Answered
    <3>2. /\ \A x \in nodes[q].answers : x = q \/ Answered(net, x, nodes[q].term, nodes[q].sent)
          /\ nodes[q].sent > 0 => \A b \in asked :
               b[1] = nodes[q].term /\ b[2] = nodes[q].sent =>
                 b[3] <= nodes[q].index \/ IsMajority(Gone(terms, net, nodes[q].term,
                   nodes[q].sent))
          /\ nodes[q].term \in Nat
      BY <1>1, TypesSay DEF Answers
    <3>. QED  BY <1>4, <1>7, <1>8, <2>1, <3>1, <3>2
  <2>6. ReadsAreFresh'
    <3>1. CASE r.node.done > s.done
      <4>1. s.sent > 0 /\ s.ready > 0 /\ s.term > 0 /\ terms[p] = s.term
            /\ \E b \in asked : b[1] = s.term /\ b[2] = s.sent
        BY <1>1, <1>3, <1>6, <1>8, <3>1 DEF Reads
      <4>2. \A q \in r.node.answers : q = p \/ Answered(net, q, s.term, s.sent)
        BY <1>8, <3>1 DEF Answered
      <4>3. ~ IsMajority(Gone(terms, net, s.term, s.sent))
        BY <1>1, <1>3, <1>8, <3>1, <4>1, <4>2, ConfirmedIsFresh
      <4>4. \A b \in asked : b[1] = s.term /\ b[2] = s.sent => b[3] <= s.index
        BY <1>1, <4>1, <4>3 DEF Answers
      <4>. QED  BY <1>1, <1>4, <1>8, <2>1, <3>1, <4>1, <4>4 DEF ReadsAreFresh
    <3>2. CASE ~ (r.node.done > s.done)
      BY <1>1, <1>4, <2>1, <3>2 DEF ReadsAreFresh
    <3>. QED  BY <3>1, <3>2
  <2>. QED  BY <1>5, <2>2, <2>3, <2>4, <2>5, <2>6 DEF Inv
<1>9. CASE /\ r.out = <<>> /\ r.node.done <= s.done
           /\ r.node = s \/ (e.tag = "Restart" /\ r.node = InitNode(s.me))
  <2>1. ~ (r.node.done > s.done)
    BY <1>1, <1>3, <1>9
  <2>2. r.node.term = terms[p] \/ r.node = InitNode(p)
    BY <1>1, <1>9 DEF Nodes
  <2>3. \A q \in r.node.answers : q = p \/ Answered(net', q, r.node.term, r.node.sent)
    BY <1>1, <1>7, <1>9, InitNodeIs DEF Answers
  <2>. QED  BY <1>1, <1>8, <1>9, <2>1, <2>2, <2>3, RangeIs, InitNodeIs
<1>10. CASE /\ e.tag = "Check" /\ e.term = s.term /\ r.node = s
            /\ r.out = <<[tag |-> "Answer", to |-> e.from, from |-> s.me,
                          term |-> s.term, read |-> e.read]>>
  <2>1. ~ (r.node.done > s.done)
    BY <1>1, <1>10
  <2>2. e.term > 0 /\ \E b \in asked : b[1] = e.term /\ b[2] = e.read
    BY <1>1, <1>10 DEF Reads
  <2>3. r.node.term = terms[p] \/ r.node = InitNode(p)
    BY <1>1, <1>10 DEF Nodes
  <2>4. \A q \in r.node.answers : q = p \/ Answered(net', q, r.node.term, r.node.sent)
    BY <1>1, <1>7, <1>10 DEF Answers
  <2>5. \A m \in Range(r.out) : m.term = s.term /\ m.from = p /\ m.read = e.read
    BY <1>1, <1>10, RangeIs
  <2>. QED  BY <1>6, <1>8, <1>10, <2>1, <2>2, <2>3, <2>4, <2>5
<1>11. CASE /\ e.tag = "Answer" /\ e.term = s.term /\ e.read = s.sent /\ s.done < s.sent
            /\ r.out = <<>> /\ r.node.term = s.term /\ r.node.ready = s.ready
            /\ r.node.sent = s.sent /\ r.node.index = s.index
            /\ r.node.answers = s.answers \cup {e.from}
            /\ r.node.done = s.done \/ (r.node.done = r.node.sent /\ IsMajority(r.node.answers))
  <2>1. net' = net
    BY <1>4, <1>11, RangeIs
  <2>2. Answered(net, e.from, s.term, s.sent)
    BY <1>11 DEF Answered
  <2>3. \A q \in r.node.answers : q = p \/ Answered(net', q, r.node.term, r.node.sent)
    BY <1>1, <1>7, <1>11, <2>2 DEF Answers
  <2>4. r.node.term = terms[p]
    BY <1>1, <1>6, <1>11 DEF Reads
  <2>. QED  BY <1>1, <1>3, <1>8, <1>11, <2>1, <2>3, <2>4, RangeIs
<1>12. CASE /\ e.tag = "Ask" /\ s.term > 0 /\ s.ready > 0 /\ s.sent = s.done
            /\ r.node.term = s.term /\ r.node.ready = s.ready /\ r.node.sent = s.sent + 1
            /\ r.node.index = s.ready /\ r.node.answers = {s.me}
            /\ r.node.done = s.done \/ (r.node.done = r.node.sent /\ IsMajority(r.node.answers))
            /\ \A i \in DOMAIN r.out :
                 /\ r.out[i].tag = "Check" /\ r.out[i].from = s.me
                 /\ r.out[i].term = s.term /\ r.out[i].read = s.sent + 1
  <2>. DEFINE t == s.term
              n == s.sent + 1
  <2>1. /\ terms[p] = t /\ <<t, s.ready>> \in commits /\ n \in Nat /\ n > s.sent
        /\ asked' = asked \cup {<<t, n, c[2]>> : c \in commits}
        /\ \A m \in Range(r.out) : m.tag = "Check" /\ m.term = t /\ m.read = n
    BY <1>1, <1>4, <1>6, <1>12 DEF Leaders, Range
  \* The read is new.
  <2>2. \A b \in asked : ~ (b[1] = t /\ b[2] = n)
    BY <1>1, <1>12, <2>1, TypesSay DEF Reads
  <2>3. \A q \in Server : q # p /\ nodes[q].ready > 0 => nodes[q].term # t
    BY <1>1, <1>12 DEF Leaders
  <2>4. Nodes'
    BY <1>1, <1>2, <1>4, <1>12, <2>1 DEF Nodes
  <2>5. Leaders'
    <3>1. \A q \in Server : nodes'[q].ready > 0 =>
            nodes[q].ready > 0 /\ nodes'[q].ready = nodes[q].ready /\ nodes'[q].term = nodes[q].term
      BY <1>4, <1>12
    <3>. QED  BY <1>1, <1>4, <3>1, LeadersStay
  <2>6. \A b \in asked' : b \in asked \/ (b[1] = t /\ b[2] = n /\ \E c \in commits : b[3] = c[2])
    BY <2>1
  <2>7. \E b \in asked' : b[1] = t /\ b[2] = n
    <3>1. <<t, n, <<t, s.ready>>[2]>> \in asked'
      BY <2>1
    <3>. QED  BY <3>1
  <2>8. Reads'
    <3>1. ASSUME NEW b \in asked'
          PROVE  /\ b[1] > 0 /\ \E c \in commits' : c[1] = b[1]
                 /\ \A q \in Server : nodes'[q].ready > 0 /\ nodes'[q].term = b[1] =>
                      b[2] <= nodes'[q].sent
      <4>1. CASE b \in asked
        BY <1>1, <1>4, <1>12, <4>1, TypesSay DEF Reads
      <4>2. CASE b \notin asked
        BY <1>1, <1>4, <1>12, <2>1, <2>3, <2>6, <3>1, <4>2
      <4>. QED  BY <4>1, <4>2
    <3>2. \A m \in net' : m.term > 0 /\ \E b \in asked' : b[1] = m.term /\ b[2] = m.read
      BY <1>1, <1>4, <1>12, <2>1, <2>7 DEF Reads
    <3>3. ASSUME NEW q \in Server, nodes'[q].sent > 0
          PROVE  /\ nodes'[q].ready > 0 /\ nodes'[q].term > 0
                 /\ \E b \in asked' : b[1] = nodes'[q].term /\ b[2] = nodes'[q].sent
      BY <1>1, <1>4, <1>12, <2>1, <2>7, <3>3 DEF Reads
    <3>. QED  BY <3>1, <3>2, <3>3 DEF Reads
  \* What another leader committed is below, or a majority is gone.
  <2>9. ASSUME NEW c \in commits PROVE c[2] <= s.ready \/ IsMajority(Gone(terms, net, t, n))
    <3>1. CASE c[1] <= t
      BY <1>1, <1>12, <3>1 DEF Leaders
    <3>2. CASE c[1] > t
      <4>1. IsMajority({q \in Server : terms[q] >= c[1]})
        BY <1>1 DEF Leaders
      <4>2. \A q \in Server : ~ Answered(net, q, t, n)
        BY <1>1, <2>2 DEF Reads, Answered
      <4>3. {q \in Server : terms[q] >= c[1]} \subseteq Gone(terms, net, t, n)
        BY <1>1, <3>2, <4>2, TypesSay DEF Gone
      <4>. QED  BY <4>1, <4>3, MoreIsMajority DEF Gone
    <3>. QED  BY <1>1, <3>1, <3>2, TypesSay
  <2>10. \A u \in Nat : \A x : IsMajority(Gone(terms, net, u, x)) =>
           IsMajority(Gone(terms', net', u, x))
    BY <1>1, <1>4, <1>5, <2>1, TypesSay, GoneStay
  <2>11. Answers'
    <3>. SUFFICES ASSUME NEW q \in Server
                  PROVE  /\ \A x \in nodes'[q].answers : x = q \/
                              Answered(net', x, nodes'[q].term, nodes'[q].sent)
                         /\ nodes'[q].sent > 0 => \A b \in asked' :
                              b[1] = nodes'[q].term /\ b[2] = nodes'[q].sent =>
                                b[3] <= nodes'[q].index \/
                                  IsMajority(Gone(terms', net', nodes'[q].term, nodes'[q].sent))
      BY DEF Answers, Gone, Answered
    <3>1. CASE q = p
      BY <1>1, <1>4, <1>12, <2>1, <2>2, <2>6, <2>9, <2>10, <3>1
    <3>2. CASE q # p
      <4>1. /\ \A x \in nodes[q].answers : x = q \/ Answered(net, x, nodes[q].term, nodes[q].sent)
            /\ nodes[q].sent > 0 => /\ nodes[q].ready > 0
                                    /\ \A b \in asked :
                                         b[1] = nodes[q].term /\ b[2] = nodes[q].sent =>
                                           b[3] <= nodes[q].index \/
                                             IsMajority(Gone(terms, net, nodes[q].term,
                                               nodes[q].sent))
            /\ nodes[q].term \in Nat
        BY <1>1, TypesSay DEF Answers, Reads
      <4>. QED  BY <1>4, <1>7, <2>3, <2>6, <2>10, <3>2, <4>1
    <3>. QED  BY <3>1, <3>2
  <2>12. ReadsAreFresh'
    <3>1. \A a \in answered : ~ (a[1] = t /\ a[2] = n)
      BY <1>1, <2>2 DEF ReadsAreFresh
    <3>2. ASSUME NEW a \in answered
          PROVE  /\ \E b \in asked' : a[1] = b[1] /\ a[2] = b[2]
                 /\ \A b \in asked' : (a[1] = b[1] /\ a[2] = b[2]) => b[3] <= a[3]
      BY <1>1, <2>1, <2>6, <3>1 DEF ReadsAreFresh
    <3>3. CASE r.node.done > s.done
      <4>1. IsMajority({p}) /\ r.node.done = n
        BY <1>1, <1>3, <1>12, <3>3
      <4>2. ~ IsMajority(Gone(terms, net, t, n))
        BY <1>1, <2>1, <4>1, ConfirmedIsFresh
      <4>3. \A b \in asked' : b[1] = t /\ b[2] = n => b[3] <= s.ready
        BY <2>2, <2>6, <2>9, <4>2
      <4>4. answered' = answered \cup {<<t, n, s.ready>>}
        BY <1>4, <1>12, <3>3, <4>1
      <4>. QED  BY <2>7, <3>2, <4>3, <4>4 DEF ReadsAreFresh
    <3>4. CASE ~ (r.node.done > s.done)
      BY <1>4, <3>2, <3>4 DEF ReadsAreFresh
    <3>. QED  BY <3>3, <3>4
  <2>. QED  BY <1>5, <2>4, <2>5, <2>8, <2>11, <2>12 DEF Inv
<1>. QED  BY <1>1, <1>9, <1>10, <1>11, <1>12, StepReads DEF r

-----------------------------------------------------------------------------
LEMMA InvNext == Inv /\ [Next]_vars => Inv'
<1>1. CASE UNCHANGED vars
  BY <1>1 DEF vars, Inv, TypeOK, Nodes, Leaders, Reads, Answers, Answered, Gone, ReadsAreFresh
<1>2. ASSUME Inv, Next PROVE Inv'
  <2>1. PICK p \in Server :
          \/ \E t \in Term, i \in Index : Report(p, t, i)
          \/ /\ \/ \E tag \in {"Ask", "Restart"} : Take(p, Step(nodes[p], [tag |-> tag]))
                \/ \E m \in net : m.to = p /\ Take(p, Step(nodes[p], m))
             /\ UNCHANGED <<terms, commits>>
    BY <1>2 DEF Next
  <2>2. CASE \E t \in Term, i \in Index : Report(p, t, i)
    BY <1>2, <2>2, InvReport
  <2>3. ASSUME NEW tag \in {"Ask", "Restart"}, Take(p, Step(nodes[p], [tag |-> tag])),
               UNCHANGED <<terms, commits>>
        PROVE  Inv'
    <3>1. [tag |-> tag] \in Event /\ [tag |-> tag].tag \notin {"Raft", "Check", "Answer"}
      BY <2>3 DEF Event, LocalEvent
    <3>. QED  BY <1>2, <2>3, <3>1, InvStep
  <2>4. ASSUME NEW m \in net, m.to = p, Take(p, Step(nodes[p], m)), UNCHANGED <<terms, commits>>
        PROVE  Inv'
    <3>1. m \in Event /\ m.tag # "Raft"
      BY <1>2 DEF Inv, TypeOK, Message, Event
    <3>. QED  BY <1>2, <2>4, <3>1, InvStep
  <2>. QED  BY <2>1, <2>2, <2>3, <2>4
<1>. QED  BY <1>1, <1>2

THEOREM InvariantHolds == Spec => []Inv
BY InvInit, InvNext, PTL DEF Spec

THEOREM ReadsStayFresh == Spec => []ReadsAreFresh
BY InvariantHolds, PTL DEF Inv
=============================================================================
