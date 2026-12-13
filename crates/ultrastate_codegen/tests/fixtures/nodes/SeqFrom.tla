\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqFrom ----
(* A sequence over a range from other than 1. *)
EXTENDS SeqBase
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.r = [i \in 2..3 |-> 0]])
====
