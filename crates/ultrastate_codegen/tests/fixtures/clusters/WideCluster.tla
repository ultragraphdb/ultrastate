\* SPDX-License-Identifier: Apache-2.0
---- MODULE WideCluster ----
(* Three WideNodes. seen records per node each level it took, paired with 0 and 7; levels records
   each node's level as it changes, shifted by 3; got, empty, the messages each node kept of the network; ups whether a
   node raised its level; marks whether a node reached level 1. The claims after Tuples are ones the printer refuses. *)
EXTENDS WideNode, Sequences, FiniteSets
VARIABLES nodes, net, seen, levels, got, ups, marks
Range(sq) == {sq[i] : i \in DOMAIN sq}
Mark == [tag : {"Lo"}] \cup [tag : {"Hi"}]
TypeOK == /\ nodes \in [Id -> Node]
          /\ net \subseteq Message
          /\ seen \in [Id -> SUBSET (Lvl \X (0..5) \X {7})]
          /\ levels \subseteq (Id \X (2..4))
          /\ got \in [Id -> SUBSET Message]
          /\ ups \subseteq Local
          /\ marks \subseteq Mark
Init == /\ nodes = [p \in Id |-> InitNode(p)]
        /\ net = {}
        /\ seen = [p \in Id |-> {}]
        /\ levels = {}
        /\ got = [p \in Id |-> {}]
        /\ ups = {}
        /\ marks = {[tag |-> "Lo"]}
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = Range(r.out) \cup net
      /\ seen' = [seen EXCEPT ![p] = (@ \cup {<<r.node.lvl, 0, 7>>}) \ {<<-1, 0, 7>>}]
      /\ levels' = IF r.node.lvl # nodes[p].lvl
                   THEN levels \cup {<<p, r.node.lvl + 3>>}
                   ELSE levels
      /\ got' = [got EXCEPT ![p] = @ \cap net]
      /\ ups' = IF e = [tag |-> "Up"] THEN ups \cup {[tag |-> "Up"]} ELSE ups
      /\ marks' = IF r.node.lvl = 1 THEN marks \cup {[tag |-> "Hi"]} ELSE marks
Next == \E p \in Id :
          \/ \E e \in Local : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)
Spec == Init /\ [][Next]_<<nodes, net, seen, levels, got, ups, marks>>
Shared == \A p, q \in Id : (seen[p] \cap seen[q]) \subseteq (seen[p] \cup seen[q])
Apart == \A p, q \in Id : p = q \/ (seen[p] \ seen[q]) \cap seen[q] = {}
Fresh == <<-1, 0, 7>> \notin seen[0]
Heard == \A m \in net : m \in net
Raised == \A p \in Id : nodes[p].lvl = -1 \/ <<p, nodes[p].lvl + 3>> \in levels
Bounded == \A p \in Id : Cardinality(seen[p]) <= 3
Tuples == \A x, y \in levels : x[1] <= 2 /\ x[2] >= 2 /\ (x[1] = y[1] => x[2] - y[2] <= 2)
Odd == 3 \in net
Whole == \A x \in levels : x = x
Past == \A x \in levels : TRUE \/ x[3] = 0
Computed == \A x \in levels : \A i \in 1..2 : x[i] >= 0
Mixed == net \cup {3} = net
NotTuple == levels \cup {0} = levels
Arity == levels \cup {<<0, 1, 2>>} = levels
Truth == levels \cup {<<TRUE, 1>>} = levels
Across == net \subseteq levels
InIds == <<0, 1>> \in Id
====
