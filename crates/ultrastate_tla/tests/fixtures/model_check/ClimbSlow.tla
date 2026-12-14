\* SPDX-License-Identifier: Apache-2.0
---- MODULE ClimbSlow ----
(* Climb under the specification Slow, which explores only the first step of Next. *)
EXTENDS Climb
Slow == Init /\ [][Next /\ count < 1]_count
====
