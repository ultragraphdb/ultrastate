\* SPDX-License-Identifier: Apache-2.0
---- MODULE Replaced ----
(* An outbox of two messages, which the configuration replaces by the empty set. *)
EXTENDS Integers, Sequences, BoundedSeq
Node == [n : 0..1]
Message == [tag : {"Ping"}, v : 0..1]
Event == [tag : {"Two"}] \cup Message
NodeOut == [node : Node, out : BSeq(Message, 2)]
MCNodeOut == {}
InitNode(p) == [n |-> 0]
Quiet(s) == [node |-> s, out |-> <<>>]
Ping(v) == [tag |-> "Ping", v |-> v]
Step(s, e) == CASE e.tag = "Two" -> [node |-> s, out |-> <<Ping(0), Ping(s.n)>>]
                [] e.tag = "Ping" -> Quiet([s EXCEPT !.n = e.v])
====
