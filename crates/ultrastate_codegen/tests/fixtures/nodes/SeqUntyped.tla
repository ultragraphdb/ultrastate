\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqUntyped ----
(* An operator whose result is a sequence of two elements, where nothing fixes its type. *)
EXTENDS SeqBase
Two(l) == <<l, 1 - l>>
Step(s, e) == CASE e.tag = "Set" -> IF Len(Two(e.l)) = 2 THEN Quiet(s) ELSE Quiet(s)
====
