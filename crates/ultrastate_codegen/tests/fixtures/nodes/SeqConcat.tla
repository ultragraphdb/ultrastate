\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqConcat ----
(* Sequences of different capacities joined. *)
EXTENDS SeqBase
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.r = @ \o s.q])
====
