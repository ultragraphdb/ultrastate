\* SPDX-License-Identifier: Apache-2.0
---- MODULE ObligationBase ----
EXTENDS Naturals
\* The types the tag fixtures share: each defines only Step.
Node == [x : 0..1]
Message == [tag : {"Note"}, v : 0..1]
Event == [tag : {"Go", "Stop"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
====
