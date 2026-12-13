\* SPDX-License-Identifier: Apache-2.0
---- MODULE ArmEvent ----
(* Arms that pass the event they match on whole. *)
EXTENDS Integers
Node == [n : 0..3]
Message == [tag : {"Set"}, l : 0..3] \cup [tag : {"Get"}]
Event == Message
InitNode(p) == [n |-> 0]
Send(s, m) == [node |-> s, out |-> <<m>>]
Echo(s, m) == Send(s, m)
Step(s, e) == CASE e.tag = "Set" -> Echo([s EXCEPT !.n = e.l], e)
               [] e.tag = "Get" -> Send(s, e)
====
