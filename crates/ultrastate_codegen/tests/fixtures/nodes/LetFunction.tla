\* SPDX-License-Identifier: Apache-2.0
---- MODULE LetFunction ----
(* A function defined as f[x \in S] == e in a LET. *)
EXTENDS SeqBase
Step(s, e) == CASE e.tag = "Set" ->
  LET f[x \in 0..1] == 1 - x IN Quiet([s EXCEPT !.q = <<f[e.l]>>])
====
