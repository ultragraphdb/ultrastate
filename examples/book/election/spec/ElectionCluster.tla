--------------------------- MODULE ElectionCluster ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* N nodes of ElectionNode and the network between them.                   *)
(*                                                                         *)
(* net holds every message ever sent; a message is delivered by taking it  *)
(* from net, which keeps it. That models loss (never delivered),           *)
(* duplication and reordering.                                             *)
(***************************************************************************)
EXTENDS ElectionNode, Sequences

VARIABLES nodes, net
vars == <<nodes, net>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

TypeOK == /\ nodes \in [Id -> Node]
          /\ net \subseteq Message

Init == /\ nodes = [p \in Id |-> InitNode(p)]
        /\ net = {}

\* Node p takes event e, when that changes the node or sends a message not
\* yet in net.
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)

Next == \E p \in Id :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)

Spec == Init /\ [][Next]_vars

\* The claim: at any moment, at most one node leads.
OneLeader == \A p, q \in Id :
               (nodes[p].leader /\ nodes[q].leader) => p = q
=============================================================================
