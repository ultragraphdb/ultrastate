\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqPast ----
(* A sequence literal past its capacity. *)
EXTENDS SeqBase
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.q = <<1, 0>>])
====
