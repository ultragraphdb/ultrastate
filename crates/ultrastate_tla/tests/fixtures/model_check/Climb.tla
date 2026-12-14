\* SPDX-License-Identifier: Apache-2.0
---- MODULE Climb ----
(* A counter that climbs to Top. Climbs is the property of the counter's own Spec: its initial
   predicate holds of the initial state and its action of every step. Skips claims steps of two,
   which no step takes. Below holds of every state; Low fails once the counter reaches Top.
   Reaches holds under the fairness of Fair. *)
EXTENDS Integers
CONSTANT Top
VARIABLE count
TypeOK == count \in 0..Top
Low == count < Top
Init == count = 0
Next == count < Top /\ count' = count + 1
Spec == Init /\ [][Next]_count
Fair == Spec /\ WF_count(Next)
Climbs == Init /\ [][count' = count + 1]_count
Skips == [][count' = count + 2]_count
Reaches == <>(count = Top)
Below == [](count <= Top)
====
