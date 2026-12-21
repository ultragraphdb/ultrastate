\* SPDX-License-Identifier: Apache-2.0
---- MODULE Crowd ----
\* A machine with more events than a check crate lists: 100,000.
EXTENDS Integers
CONSTANT Most
Node == [on : BOOLEAN]
Message == [tag : {"On"}]
Event == [tag : {"Name"}, id : 0..Most]
InitNode == [on |-> FALSE]
Step(s, e) ==
  CASE e.tag = "Name" -> [node |-> [s EXCEPT !.on = e.id = Most], out |-> <<[tag |-> "On"]>>]
====
