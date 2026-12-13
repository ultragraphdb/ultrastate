\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqBase ----
(* The node the sequence fixtures share: two queues of different capacities. *)
EXTENDS Integers, Sequences, BoundedSeq
Node == [q : BSeq(0..1, 1), r : BSeq(0..1, 2)]
Message == [tag : {"Set"}, l : 0..1]
Event == Message
InitNode(p) == [q |-> <<>>, r |-> <<>>]
Quiet(s) == [node |-> s, out |-> <<>>]
====
