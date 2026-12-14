\* SPDX-License-Identifier: Apache-2.0
---- MODULE ReplacedOver ----
(* An outbox of two messages, which the configuration replaces by an outbox of three; Three
   sends three. *)
EXTENDS Integers, Sequences, BoundedSeq
Node == [n : 0..1]
Message == [tag : {"Ping"}, v : 0..1]
Event == [tag : {"Three"}] \cup Message
NodeOut == [node : Node, out : BSeq(Message, 2)]
MCNodeOut == [node : Node, out : BSeq(Message, 3)]
InitNode(p) == [n |-> 0]
Quiet(s) == [node |-> s, out |-> <<>>]
Ping(v) == [tag |-> "Ping", v |-> v]
Step(s, e) ==
  CASE e.tag = "Three" -> [node |-> s, out |-> Append(<<Ping(0), Ping(1)>>, Ping(s.n))]
    [] e.tag = "Ping" -> Quiet([s EXCEPT !.n = e.v])
====
