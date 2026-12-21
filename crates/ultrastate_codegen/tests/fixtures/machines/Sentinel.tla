\* SPDX-License-Identifier: Apache-2.0
---- MODULE Sentinel ----
\* A machine whose field holds -1, which --unsigned does not store.
EXTENDS Integers
None == -1
OptSlot == (0..1) \cup {None}
Node == [slot : OptSlot]
Message == [tag : {"Slot"}]
Event == [tag : {"Take", "Free"}]
InitNode == [slot |-> None]
Step(s, e) ==
  CASE e.tag = "Take" -> [node |-> [s EXCEPT !.slot = 1], out |-> <<[tag |-> "Slot"]>>]
    [] e.tag = "Free" -> [node |-> [s EXCEPT !.slot = None], out |-> <<>>]
====
