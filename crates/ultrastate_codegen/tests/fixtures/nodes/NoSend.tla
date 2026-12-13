\* SPDX-License-Identifier: Apache-2.0
---- MODULE NoSend ----
(* A node that never sends. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.level = e.l])
====
