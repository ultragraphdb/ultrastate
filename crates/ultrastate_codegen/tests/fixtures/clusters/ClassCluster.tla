\* SPDX-License-Identifier: Apache-2.0
---- MODULE ClassCluster ----
(* Two ClassNodes and the network between them, which starts with no message. *)
EXTENDS ClassNode, Sequences
VARIABLES nodes, net
Range(sq) == {sq[i] : i \in DOMAIN sq}
TypeOK == nodes \in [Id -> Node] /\ net \subseteq Message
Init == nodes = [p \in Id |-> InitNode(p)] /\ net = {}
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
