\* SPDX-License-Identifier: Apache-2.0
---- MODULE ForwardOpt ----
(* An event sent as a message in an outbox no NodeOut declares, after an arm that sends a
   message built as a record. *)
EXTENDS Integers
Node == [id : 0..1, level : 0..3]
Message == [tag : {"Set"}, l : 0..3]
LocalEvent == [tag : {"Tick"}, l : 0..3]
Event == LocalEvent \cup Message
InitNode(p) == [id |-> p, level |-> 0]
Step(s, e) == CASE e.tag = "Tick" -> [node |-> s, out |-> <<[tag |-> "Set", l |-> e.l]>>]
                [] e.tag = "Set" -> [node |-> s, out |-> <<e>>]
====
