\* SPDX-License-Identifier: Apache-2.0
---- MODULE Hyphen ----
(* Strings and tags with hyphens, which no Rust name holds. *)
EXTENDS Integers
Mode == {"normal", "view-change"}
Node == [n : 0..3, mode : Mode]
Message == [tag : {"start-view"}, l : 0..3] \cup [tag : {"do-view-change"}]
Event == Message
InitNode(p) == [n |-> 0, mode |-> "normal"]
Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]
Step(s, e) == CASE e.tag = "start-view" -> Quiet([s EXCEPT !.n = e.l, !.mode = "normal"])
               [] e.tag = "do-view-change" ->
                    Send([s EXCEPT !.mode = "view-change"], [tag |-> "start-view", l |-> s.n])
====
