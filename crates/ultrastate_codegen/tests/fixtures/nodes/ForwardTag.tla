\* SPDX-License-Identifier: Apache-2.0
---- MODULE ForwardTag ----
(* An event of a tag Message lacks, sent as a message. *)
EXTENDS Integers, Sequences, BoundedSeq
Node == [id : 0..1, level : 0..3]
Message == [tag : {"Set"}, l : 0..3]
LocalEvent == [tag : {"Tick"}, l : 0..3]
Event == LocalEvent \cup Message
NodeOut == [node : Node, out : BSeq(Message, 1)]
InitNode(p) == [id |-> p, level |-> 0]
Step(s, e) == CASE e.tag = "Set" -> [node |-> s, out |-> <<>>]
                [] e.tag = "Tick" -> [node |-> s, out |-> <<e>>]
====
