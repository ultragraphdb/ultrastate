\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqDomain ----
(* A sequence over a set other than a range. *)
EXTENDS SeqBase
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.r = [i \in {1} |-> 0]])
====
