\* SPDX-License-Identifier: Apache-2.0
---- MODULE TinyNode ----
(* A node that counts to its limit, tells another node its count, adopts a greater count it
   is told and acknowledges it, and forgets its count when it crashes. *)
EXTENDS Integers
Id == 0..1
Val == 0..1
Node == [me : Id, v : Val, acked : BOOLEAN]
Message == [tag : {"Push"}, to : Id, from : Id, v : Val] \cup [tag : {"Ack"}, to : Id]
LocalEvent == [tag : {"Bump"}] \cup [tag : {"Tell"}, to : Id] \cup [tag : {"Crash"}]
Event == LocalEvent \cup Message
InitNode(p) == [me |-> p, v |-> 0, acked |-> FALSE]
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) ==
  CASE e.tag = "Bump" -> IF s.v = 0 THEN Quiet([s EXCEPT !.v = 1]) ELSE Quiet(s)
    [] e.tag = "Tell" ->
         IF e.to # s.me
         THEN [node |-> s, out |-> <<[tag |-> "Push", to |-> e.to, from |-> s.me, v |-> s.v]>>]
         ELSE Quiet(s)
    [] e.tag = "Crash" -> Quiet([s EXCEPT !.v = 0, !.acked = FALSE])
    [] e.tag = "Push" ->
         IF e.v > s.v
         THEN [node |-> [s EXCEPT !.v = e.v], out |-> <<[tag |-> "Ack", to |-> e.from]>>]
         ELSE Quiet(s)
    [] e.tag = "Ack" -> Quiet([s EXCEPT !.acked = TRUE])
====
