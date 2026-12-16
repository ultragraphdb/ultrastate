\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
---- MODULE RichCluster ----
(* Two RichNodes and the network between them. logged records each entry a node's log took,
   through a set map of tuples. The configuration replaces NodeOut by MCNodeOut and Kind by
   MCKind. *)
EXTENDS RichNode
VARIABLES nodes, net, logged
MCNodeOut == {}
MCKind == {"only"}
Range(sq) == {sq[i] : i \in DOMAIN sq}
Logged(p, old, new) == {<<p, k, new.log[k]>> : k \in (Len(old.log) + 1)..Len(new.log)}
TypeOK == /\ nodes \in [Id -> Node]
          /\ net \subseteq Message
          /\ logged \subseteq (Id \X (1..2) \X Val)
Init == /\ nodes = [p \in Id |-> InitNode(p)]
        /\ net = {}
        /\ logged = {}
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ logged' = logged \cup Logged(p, nodes[p], r.node)
Next == \E p \in Id :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)
Spec == Init /\ [][Next]_<<nodes, net, logged>>
====
