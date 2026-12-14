\* SPDX-License-Identifier: Apache-2.0
---- MODULE OutboxReplaced ----
\* Outbox, whose configuration replaces NodeOut by an outbox of four messages.
EXTENDS Outbox
MCNodeOut == [node : Node, out : BSeq(Message, 4)]
====
