\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqTwo ----
(* A sequence of a function of two arguments. *)
EXTENDS SeqBase
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.r = [i \in 1..1, j \in 1..1 |-> 0]])
====
