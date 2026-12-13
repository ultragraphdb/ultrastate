\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqLen ----
(* Len of a set. *)
EXTENDS SeqBase
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.q = <<Len({1})>>])
====
