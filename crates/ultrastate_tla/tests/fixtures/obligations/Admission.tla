\* SPDX-License-Identifier: Apache-2.0
---- MODULE Admission ----
\* Each arm leaves Node, or Message, in one way membership must catch.
EXTENDS Integers
NoSlot == [got |-> FALSE, n |-> 0]
Slot == {NoSlot} \cup [got : {TRUE}, n : 0..1]
Node == [f : [0..1 -> 0..1], v : Slot]
Message == [tag : {"Big"}, a : 0..1, b : 0..1, c : 0..1]
Event == [tag : {"Few", "Grow", "NearSentinel", "Sentinel", "BigMessage", "Extra"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) ==
  CASE e.tag = "Few" -> Quiet([s EXCEPT !.f = [i \in {0} |-> 0]])
    [] e.tag = "Grow" -> Quiet([f |-> s.f, v |-> s.v, extra |-> 0])
    [] e.tag = "NearSentinel" -> Quiet([s EXCEPT !.v = [got |-> FALSE, n |-> 1]])
    [] e.tag = "Sentinel" -> Quiet([s EXCEPT !.v = NoSlot])
    [] e.tag = "BigMessage" ->
         [node |-> s, out |-> <<[tag |-> "Big", a |-> 0, b |-> 0, c |-> 5]>>]
    [] e.tag = "Extra" -> [node |-> s, out |-> <<>>, junk |-> 1]
    [] e.tag = "Big" -> Quiet(s)
====
