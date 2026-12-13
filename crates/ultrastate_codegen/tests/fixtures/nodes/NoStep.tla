\* SPDX-License-Identifier: Apache-2.0
---- MODULE NoStep ----
(* A node without Step. *)
EXTENDS NodeBase
InitNode(p) == [id |-> p, level |-> 0]
====
