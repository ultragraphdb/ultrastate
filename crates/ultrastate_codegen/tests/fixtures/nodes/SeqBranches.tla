\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqBranches ----
(* IF branches that are sequences of two elements each, where nothing fixes their type: neither
   branch alone types the other. *)
EXTENDS SeqBase
Two(l) == IF l = 0 THEN <<l, 1>> ELSE <<1, l>>
Step(s, e) == CASE e.tag = "Set" -> IF Len(Two(e.l)) = 2 THEN Quiet(s) ELSE Quiet(s)
====
