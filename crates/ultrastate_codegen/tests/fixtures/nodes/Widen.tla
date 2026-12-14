\* SPDX-License-Identifier: Apache-2.0
---- MODULE Widen ----
(* A message built as a record, stored where an Event is expected. *)
EXTENDS Integers, Sequences, BoundedSeq
Message == [tag : {"Set"}, l : 0..3]
LocalEvent == [tag : {"Tick"}]
Event == LocalEvent \cup Message
Node == [id : 0..1, last : Event]
NodeOut == [node : Node, out : BSeq(Message, 1)]
InitNode(p) == [id |-> p, last |-> [tag |-> "Tick"]]
Step(s, e) == CASE e.tag = "Set" -> [node |-> [s EXCEPT !.last = [tag |-> "Set", l |-> e.l]],
                                     out |-> <<>>]
                [] e.tag = "Tick" -> [node |-> s, out |-> <<>>]
====
