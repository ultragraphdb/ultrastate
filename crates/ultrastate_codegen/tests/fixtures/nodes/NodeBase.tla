\* SPDX-License-Identifier: Apache-2.0
---- MODULE NodeBase ----
(* The node the small fixtures share: its Event is its Message. *)
EXTENDS Integers
VARIABLE x
Level == 0..100000
Node == [id : 0..1, level : Level]
Message == [tag : {"Set"}, l : Level]
Event == Message
Quiet(s) == [node |-> s, out |-> <<>>]
TypeOK == x \in 0..1
====
