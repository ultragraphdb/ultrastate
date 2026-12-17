------------------------- MODULE RaftTransferCluster -------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* N servers of RaftTransfer and the network between them. The events Raft *)
(* and Holds stand for a whole Raft cluster beside them. The claims need   *)
(* no promise of it.                                                       *)
(*                                                                         *)
(* net holds every message ever sent; a message is delivered by taking it  *)
(* from net, which keeps it. That models loss (never delivered),           *)
(* duplication and reordering.                                             *)
(*                                                                         *)
(* Two history variables hold what the claims speak of: begun, each        *)
(* transfer, as <<the leader's term, the leader, the target>>; held, the   *)
(* target of each transfer that held the leader's log, as <<the leader's   *)
(* term, the target>>.                                                     *)
(***************************************************************************)
EXTENDS RaftTransfer

VARIABLES nodes, net, begun, held
vars == <<nodes, net, begun, held>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

TypeOK == /\ nodes \in [Server -> Node]
          /\ net \subseteq Message
          /\ begun \subseteq Term \X Server \X Server
          /\ held \subseteq Term \X Server

Init == /\ nodes = [p \in Server |-> InitNode(p)]
        /\ net = {}
        /\ begun = {}
        /\ held = {}

\* Server p takes event e, when that changes the server or sends a message
\* not yet in net.
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ begun' = CASE e.tag = "Transfer" ->
                       IF r.node.target # nodes[p].target
                       THEN begun \cup {<<r.node.term, p, r.node.target>>} ELSE begun
                   [] OTHER -> begun
      /\ held' = CASE e.tag = "Holds" ->
                      IF e.server = nodes[p].target
                      THEN held \cup {<<nodes[p].term, e.server>>} ELSE held
                  [] OTHER -> held

Next == \E p \in Server :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
\* Only a leader refuses commands, and only for a transfer that began in its
\* term: every new leader takes them.
EndsWithItsTerm ==
  \A p \in Server : nodes[p].target # Nil =>
    nodes[p].leads /\ <<nodes[p].term, p, nodes[p].target>> \in begun

\* A server is told to stand only once it held the log of the leader that
\* hands over to it in this term.
StandsWhenReady ==
  \A p \in Server : nodes[p].stand => <<nodes[p].term, p>> \in held
=============================================================================
