\* SPDX-License-Identifier: Apache-2.0
---- MODULE DigitTag ----
(* A tag that names no Rust variant: it starts with a digit. *)
EXTENDS Integers
Node == [n : 0..3]
Message == [tag : {"2pc"}, l : 0..3]
Event == Message
InitNode(p) == [n |-> 0]
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) == CASE e.tag = "2pc" -> Quiet([s EXCEPT !.n = e.l])
====
