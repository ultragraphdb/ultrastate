\* SPDX-License-Identifier: Apache-2.0
---- MODULE Outbox ----
\* A queue of a capacity in the node, and an outbox of three messages.
EXTENDS Integers, Sequences, BoundedSeq
Peer == 0..2
Node == [q : BSeq(0..1, 2), n : 0..2]
Message == [tag : {"Ping"}, to : Peer]
Event == [tag : {"Push", "Pop", "Broadcast", "Echo", "Grow", "Stray", "Flood"}, v : 0..1]
         \cup Message
NodeOut == [node : Node, out : BSeq(Message, 3)]
Quiet(s) == [node |-> s, out |-> <<>>]
Ping(p) == [tag |-> "Ping", to |-> p]
Step(s, e) ==
  CASE e.tag = "Push" ->
         IF Len(s.q) < 2 THEN Quiet([s EXCEPT !.q = Append(@, e.v)]) ELSE Quiet(s)
    [] e.tag = "Pop" ->
         IF s.q # <<>> THEN Quiet([s EXCEPT !.q = Tail(@), !.n = Head(s.q)]) ELSE Quiet(s)
    [] e.tag = "Broadcast" -> [node |-> s, out |-> [p \in 1..3 |-> Ping(p - 1)]]
    [] e.tag = "Echo" -> [node |-> s, out |-> <<Ping(e.v), Ping(s.n)>> \o <<Ping(2)>>]
    \* Appends past the queue's capacity once it holds two.
    [] e.tag = "Grow" -> Quiet([s EXCEPT !.q = Append(@, e.v)])
    \* An element outside the queue's elements.
    [] e.tag = "Stray" -> Quiet([s EXCEPT !.q = <<e.v + 2>>])
    \* Four messages, past the outbox's three.
    [] e.tag = "Flood" -> [node |-> s, out |-> <<Ping(0)>> \o [p \in 1..3 |-> Ping(p - 1)]]
    [] e.tag = "Ping" -> Quiet(s)
====
