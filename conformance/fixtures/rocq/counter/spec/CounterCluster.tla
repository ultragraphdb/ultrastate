---------------------------- MODULE CounterCluster ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* N servers of Counter and the network between them. The history variable *)
(* full holds each server that told another that it had counted to Max.    *)
(***************************************************************************)
EXTENDS Counter

VARIABLES nodes, net, full
vars == <<nodes, net, full>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

TypeOK == /\ nodes \in [Server -> Node]
          /\ net \subseteq Message
          /\ full \subseteq Server

Init == /\ nodes = [p \in Server |-> InitNode(p)]
        /\ net = {}
        /\ full = {}

Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ full' = CASE e.tag = "Tell" ->
                      IF nodes[p].count = Max THEN full \cup {p} ELSE full
                  [] OTHER -> full

Next == \E p \in Server :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)

Spec == Init /\ [][Next]_vars

\* A server hears only of servers that have counted to Max.
HeardOfFull == \A p \in Server : nodes[p].heard # Nil => nodes[nodes[p].heard].count = Max
\* A server that told it was full has counted to Max.
FullIsFull == \A p \in Server : p \in full => nodes[p].count = Max
=============================================================================
