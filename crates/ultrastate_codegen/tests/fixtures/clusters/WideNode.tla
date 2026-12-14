\* SPDX-License-Identifier: Apache-2.0
---- MODULE WideNode ----
(* A node that raises its level, shouts it to both other nodes at once, and takes a higher
   level it hears. Its local events are named Local, its outbox holds two messages. *)
EXTENDS Integers, BoundedSeq
Id == 0..2
Lvl == -1..1
Node == [me : Id, lvl : Lvl]
Message == [tag : {"Ping"}, to : Id, lvl : Lvl]
Local == [tag : {"Up"}] \cup [tag : {"Shout"}]
Event == Local \cup Message
NodeOut == [node : Node, out : BSeq(Message, 2)]
InitNode(p) == [me |-> p, lvl |-> -1]
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) ==
  CASE e.tag = "Up" -> IF s.lvl < 1 THEN Quiet([s EXCEPT !.lvl = s.lvl + 1]) ELSE Quiet(s)
    [] e.tag = "Shout" ->
         [node |-> s, out |-> <<[tag |-> "Ping", to |-> (s.me + 1) % 3, lvl |-> s.lvl],
                                [tag |-> "Ping", to |-> (s.me + 2) % 3, lvl |-> s.lvl]>>]
    [] e.tag = "Ping" -> IF e.lvl > s.lvl THEN Quiet([s EXCEPT !.lvl = e.lvl]) ELSE Quiet(s)
====
