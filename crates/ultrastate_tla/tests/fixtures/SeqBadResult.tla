\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqBadResult ----
\* A step's result type whose outbox holds events rather than messages.
EXTENDS Integers, BoundedSeq
Node == [x : 0..1]
Message == [tag : {"M"}, v : 0..1]
Event == [tag : {"Go"}] \cup Message
NodeOut == [node : Node, out : BSeq(Event, 2)]
====
