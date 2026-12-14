\* SPDX-License-Identifier: Apache-2.0
---- MODULE Mirror ----
(* A counter that climbs to Top. Refines states that it refines Climb; Mixed adds an initial
   predicate of Mirror's own to Climb's Spec, so not all of it is Climb's. OnlyInit is Climb's
   initial predicate alone, and Steps Climb's initial predicate with an action of Mirror's own:
   neither states a refinement. *)
EXTENDS Integers
CONSTANT Top
VARIABLE count
Init == count = 0
Next == count < Top /\ count' = count + 1
Spec == Init /\ [][Next]_count
C == INSTANCE Climb
Refines == C!Spec
Mixed == C!Spec /\ count = 0
OnlyInit == C!Init
Steps == C!Init /\ [][count' = count + 1]_count
====
