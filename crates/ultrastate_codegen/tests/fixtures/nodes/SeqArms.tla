\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqArms ----
(* CASE arms that are sequences of two elements each, where nothing fixes their type: no arm
   alone types the others. *)
EXTENDS SeqBase
Two(m, l) == IF l = 0 THEN <<>> ELSE CASE m.tag = "Set" -> <<l, 1>> [] OTHER -> <<1, l>>
Step(s, e) == CASE e.tag = "Set" -> IF Len(Two(e, e.l)) = 2 THEN Quiet(s) ELSE Quiet(s)
====
