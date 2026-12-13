\* SPDX-License-Identifier: Apache-2.0
---- MODULE Overflow ----
(* An intermediate past i32: the cube of a level. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
Step(s, e) == CASE e.tag = "Set" ->
  Quiet([s EXCEPT !.level = (e.l * e.l * e.l) % 100001])
====
