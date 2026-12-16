\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
---- MODULE DenseCluster ----
(* Two DenseNodes and the network between them. The configuration replaces NodeOut by
   MCNodeOut. *)
EXTENDS DenseNode
VARIABLES nodes, net
MCNodeOut == {}
Range(sq) == {sq[i] : i \in DOMAIN sq}
TypeOK == /\ nodes \in [Id -> Node]
          /\ net \subseteq Message
Init == /\ nodes = [p \in Id |-> InitNode(p)]
        /\ net = {}
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
Next == \E p \in Id :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)
Spec == Init /\ [][Next]_<<nodes, net>>
====
