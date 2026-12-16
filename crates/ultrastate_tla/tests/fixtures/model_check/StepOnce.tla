\* SPDX-License-Identifier: Apache-2.0
---- MODULE StepOnce ----
(* Two counters that Step moves, modulo Limit + 1. Next applies Step in an action, to the result
   of another Step, and through the function Moved; Moves reads it in an invariant. Step does not
   evaluate on the count Bad. *)
EXTENDS Integers
CONSTANTS Limit, Bad
VARIABLE nodes
Id == 0..1
Node == 0..Limit
Event == {"inc", "reset"}
InitNode(p) == 0
Step(s, e) ==
  CASE e = "inc" -> [node |-> (s + 1) % (Limit + 1) + 0 \div (Bad - s), out |-> <<>>]
    [] e = "reset" -> [node |-> 0, out |-> <<>>]
Moved[s \in Node] == Step(s, "inc").node
Init == nodes = [p \in Id |-> InitNode(p)]
Take(p, e) == LET r == Step(nodes[p], e) IN nodes' = [nodes EXCEPT ![p] = r.node]
Next == \/ \E p \in Id, e \in Event : Take(p, e)
        \/ nodes' = [nodes EXCEPT ![0] = Step(Step(nodes[0], "inc").node, "inc").node]
        \/ nodes' = [nodes EXCEPT ![1] = Moved[nodes[1]]]
Moves == \A p \in Id : Step(nodes[p], "reset").node = 0
====
