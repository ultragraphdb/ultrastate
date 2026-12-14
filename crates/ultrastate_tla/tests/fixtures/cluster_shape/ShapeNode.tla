\* SPDX-License-Identifier: Apache-2.0
---- MODULE ShapeNode ----
(* A node of two values that tells another node its value. *)
EXTENDS Integers
Id == 0..1
Node == [me : Id, v : 0..1]
Message == [tag : {"Push"}, to : Id, v : 0..1]
LocalEvent == [tag : {"Bump"}] \cup [tag : {"Tell"}, to : Id]
Event == LocalEvent \cup Message
InitNode(p) == [me |-> p, v |-> 0]
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) ==
  CASE e.tag = "Bump" -> Quiet([s EXCEPT !.v = 1])
    [] e.tag = "Tell" -> [node |-> s, out |-> <<[tag |-> "Push", to |-> e.to, v |-> s.v]>>]
    [] e.tag = "Push" -> Quiet([s EXCEPT !.v = e.v])
====
