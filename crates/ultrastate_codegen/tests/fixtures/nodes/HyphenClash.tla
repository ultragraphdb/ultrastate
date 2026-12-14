\* SPDX-License-Identifier: Apache-2.0
---- MODULE HyphenClash ----
(* Two strings that name one Rust variant. *)
EXTENDS Integers
Mode == {"view-change", "view_change"}
Node == [n : 0..3, mode : Mode]
Message == [tag : {"Set"}, l : 0..3]
Event == Message
InitNode(p) == [n |-> 0, mode |-> "view-change"]
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) == CASE e.tag = "Set" -> Quiet([s EXCEPT !.n = e.l])
====
