\* SPDX-License-Identifier: Apache-2.0
---- MODULE ForwardField ----
(* A value of another union, matched to a tag Message has with other field types, sent as a
   message. *)
EXTENDS Integers, Sequences, BoundedSeq
Last == [tag : {"Set"}, l : 0..7] \cup [tag : {"None"}]
Node == [id : 0..1, last : Last]
Message == [tag : {"Set"}, l : 0..3]
Event == Message
NodeOut == [node : Node, out : BSeq(Message, 1)]
InitNode(p) == [id |-> p, last |-> [tag |-> "None"]]
Forward(s, x) == CASE x.tag = "Set" -> [node |-> s, out |-> <<x>>]
                   [] x.tag = "None" -> [node |-> s, out |-> <<>>]
Step(s, e) == CASE e.tag = "Set" -> Forward(s, s.last)
====
