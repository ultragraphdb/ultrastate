-------------------------------- MODULE Cell ---------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A cluster with a field of every type a node can hold. The tests add     *)
(* definitions to it, or change a line.                                    *)
(***************************************************************************)
EXTENDS Integers, FiniteSets

CONSTANTS N, Max, Buggy

ASSUME Sizes == N \in Nat \ {0} /\ Max \in Nat

Server == 0..(N - 1)
Term == 0..Max
Nil == -1
Role == {"idle", "busy"}

None == [some |-> FALSE, val |-> Nil]
Slot == {None} \cup [some : {TRUE}, val : Term]

Node == [me : Server, term : Term, lead : Server \cup {Nil}, flag : BOOLEAN,
         role : Role, seen : SUBSET Server, count : [Server -> Term],
         slots : [Server -> Slot]]

Message == [tag : {"Ping"}, to : Server, term : Term]
      \cup [tag : {"Pong"}, to : Server, from : Server]
LocalEvent == [tag : {"Tick", "Stop"}]
         \cup [tag : {"Pick"}, q : SUBSET Server, d : Term]

InitNode(p) == [me |-> p, term |-> 0, lead |-> Nil, flag |-> FALSE,
                role |-> "idle", seen |-> {}, count |-> [x \in Server |-> 0],
                slots |-> [x \in Server |-> None]]

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

Step(s, e) ==
  CASE e.tag = "Tick" ->
         IF s.term < Max THEN Quiet([s EXCEPT !.term = @ + 1]) ELSE Quiet(s)
    [] e.tag = "Stop" -> Quiet(InitNode(s.me))
    [] e.tag = "Pick" -> Quiet([s EXCEPT !.seen = e.q, !.count[s.me] = e.d])
    [] e.tag = "Ping" -> Send(s, [tag |-> "Pong", to |-> s.me, from |-> e.to])
    [] e.tag = "Pong" -> Quiet([s EXCEPT !.seen = @ \cup {e.from}])

VARIABLES nodes, net, grown, last
vars == <<nodes, net, grown, last>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

TypeOK == /\ nodes \in [Server -> Node]
          /\ net \subseteq Message
          /\ grown \in [Server -> SUBSET (Term \X Server)]
          /\ last \in [Server -> Term]

Init == /\ nodes = [p \in Server |-> InitNode(p)]
        /\ net = {}
        /\ grown = [p \in Server |-> {}]
        /\ last = [p \in Server |-> 0]

Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ grown' = IF r.node.term > nodes[p].term
                  THEN [grown EXCEPT ![p] = @ \cup {<<r.node.term, p>>}] ELSE grown
      /\ last' = [last EXCEPT ![p] = r.node.term]

Next == \E p \in Server :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)

Holds == TypeOK /\ \A p \in Server : nodes[p].term = last[p]
=============================================================================
