\* SPDX-License-Identifier: Apache-2.0
---- MODULE Mirror ----
(* A counter that climbs to Top. Refines states that it refines Climb; Mixed adds an initial
   predicate of Mirror's own to Climb's Spec, so not all of it is Climb's. *)
EXTENDS Integers
CONSTANT Top
VARIABLE count
Init == count = 0
Next == count < Top /\ count' = count + 1
Spec == Init /\ [][Next]_count
C == INSTANCE Climb
Refines == C!Spec
Mixed == C!Spec /\ count = 0
====
