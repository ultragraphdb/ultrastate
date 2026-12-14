\* SPDX-License-Identifier: Apache-2.0
---- MODULE ShapeCluster ----
(* The cluster shape TLA-core requires, the history variable assigned before the guard. The
   tests derive each refused shape from this module by replacing one line. *)
EXTENDS ShapeNode
VARIABLES nodes, net, hist
Range(sq) == {sq[i] : i \in DOMAIN sq}
TypeOK == /\ nodes \in [Id -> Node] /\ net \subseteq Message /\ hist \in [Id -> SUBSET Id]
Init == /\ nodes = [p \in Id |-> InitNode(p)]
        /\ net = {}
        /\ hist = [p \in Id |-> {}]
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ hist' = [hist EXCEPT ![p] = @ \cup {r.node.v}]
      /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
Next == \E p \in Id :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)
====
