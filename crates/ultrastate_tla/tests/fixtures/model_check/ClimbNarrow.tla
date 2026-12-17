\* SPDX-License-Identifier: Apache-2.0
---- MODULE ClimbNarrow ----
(* Climb under a specification whose initial predicate is Init and a predicate of its own. *)
EXTENDS Climb
Narrow == Init /\ count < Top /\ [][Next]_count
====
