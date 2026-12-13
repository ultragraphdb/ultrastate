\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqApply ----
(* A sequence applied to two arguments. *)
EXTENDS SeqBase
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.q = <<s.r[1, 2]>>])
====
