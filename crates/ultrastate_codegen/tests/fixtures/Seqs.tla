\* SPDX-License-Identifier: Apache-2.0
---- MODULE Seqs ----
(* Sequences of a capacity: a queue in the node, and an outbox of three messages that holds one
   to every peer. Expected holds what Step makes of every node and event. *)
EXTENDS Integers, Sequences, BoundedSeq

Peer == 0..2
Node == [q : BSeq(0..3, 3), last : 0..3]
Message == [tag : {"Ping"}, to : Peer, v : 0..3]
Event == [tag : {"Push", "Pop", "Peek", "Swap", "Broadcast", "Echo", "Drain", "Fill", "Same",
                 "Mark"}, v : 0..3] \cup Message
NodeOut == [node : Node, out : BSeq(Message, 3)]

InitNode(p) == [q |-> <<>>, last |-> 0]
Quiet(s) == [node |-> s, out |-> <<>>]
Ping(p, x) == [tag |-> "Ping", to |-> p, v |-> x]

Step(s, e) ==
  CASE e.tag = "Push" ->
         IF Len(s.q) < 3 THEN Quiet([s EXCEPT !.q = Append(@, e.v)]) ELSE Quiet(s)
    [] e.tag = "Pop" ->
         IF s.q # <<>> THEN Quiet([s EXCEPT !.q = Tail(@), !.last = Head(s.q)]) ELSE Quiet(s)
    [] e.tag = "Peek" ->
         IF e.v >= 1 /\ e.v <= Len(s.q) THEN Quiet([s EXCEPT !.last = s.q[e.v]]) ELSE Quiet(s)
    [] e.tag = "Swap" ->
         Quiet([s EXCEPT !.q = IF Len(@) >= 2 THEN <<@[2], @[1]>> \o Tail(Tail(@)) ELSE @])
    \* One message to every peer.
    [] e.tag = "Broadcast" -> [node |-> s, out |-> [p \in 1..3 |-> Ping(p - 1, e.v)]]
    [] e.tag = "Echo" ->
         [node |-> s,
          out |-> IF Len(s.q) >= 1 THEN <<Ping(0, Head(s.q))>> \o <<Ping(1, e.v)>> ELSE <<>>]
    \* One message per item of the queue, which it empties.
    [] e.tag = "Drain" ->
         [node |-> [s EXCEPT !.q = <<>>], out |-> [i \in 1..Len(s.q) |-> Ping(i - 1, s.q[i])]]
    [] e.tag = "Fill" -> Quiet([s EXCEPT !.q = <<e.v, e.v>>])
    [] e.tag = "Same" -> Quiet([s EXCEPT !.last = IF s.q = <<e.v>> \/ <<>> = s.q THEN 1 ELSE 0])
    [] e.tag = "Mark" -> Quiet([s EXCEPT !.last = e.v])
    \* A sequence of at most one message, read by the condition and sent by each branch.
    [] e.tag = "Ping" ->
         LET one == IF e.v > 1 THEN <<Ping(e.to, e.v)>> ELSE <<>>
         IN  IF one # <<>> THEN [node |-> s, out |-> one]
             ELSE [node |-> [s EXCEPT !.last = 0], out |-> one]

\* Every node, as m + 4 * n: last = m, and the n-th queue, the shortest first, each length's
\* queues as base-4 digits, the first item lowest. Every event, local events first.
Digit(r, k) == (r \div (IF k = 0 THEN 1 ELSE IF k = 1 THEN 4 ELSE 16)) % 4
Q(n) == CASE n = 0 -> <<>>
          [] n <= 4 -> <<n - 1>>
          [] n <= 20 -> <<Digit(n - 5, 0), Digit(n - 5, 1)>>
          [] OTHER -> <<Digit(n - 21, 0), Digit(n - 21, 1), Digit(n - 21, 2)>>
St(i) == [q |-> Q(i \div 4), last |-> i % 4]
Tags == <<"Push", "Pop", "Peek", "Swap", "Broadcast", "Echo", "Drain", "Fill", "Same", "Mark">>
Ev(j) == IF j < 40 THEN [tag |-> Tags[(j \div 4) + 1], v |-> j % 4]
         ELSE Ping((j - 40) \div 4, (j - 40) % 4)
Outcome(o) == <<o.node.q, o.node.last, [k \in 1..Len(o.out) |-> <<o.out[k].to, o.out[k].v>>]>>
Expected == [k \in 0..(340 * 52 - 1) |-> Outcome(Step(St(k \div 52), Ev(k % 52)))]
====
