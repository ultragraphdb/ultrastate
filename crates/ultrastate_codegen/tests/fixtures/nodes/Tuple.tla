\* SPDX-License-Identifier: Apache-2.0
---- MODULE Tuple ----
(* A tuple as a value. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.level = <<e.l, 1>>[1]])
====
