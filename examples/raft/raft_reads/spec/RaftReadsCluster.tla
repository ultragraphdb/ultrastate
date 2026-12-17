-------------------------- MODULE RaftReadsCluster ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* N servers of RaftReads and the network between them. The events Raft    *)
(* may report any term and index, so the claims need no promise of Raft.   *)
(*                                                                         *)
(* net holds every message ever sent; a message is delivered by taking it  *)
(* from net, which keeps it. That models loss (never delivered),           *)
(* duplication and reordering.                                             *)
(*                                                                         *)
(* Three history variables hold what the claims speak of:                  *)
(* - asked: each read begun, as <<the leader, its term, the read>>;        *)
(* - still: for each question a server answered, <<the leader, its term,   *)
(*   the read, the server>>: it took the question while its Raft was in    *)
(*   that term;                                                            *)
(* - answered: each read confirmed, as <<the leader, its term, the read>>. *)
(***************************************************************************)
EXTENDS RaftReads

VARIABLES nodes, net, asked, still, answered
vars == <<nodes, net, asked, still, answered>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

TypeOK == /\ nodes \in [Server -> Node]
          /\ net \subseteq Message
          /\ asked \subseteq Server \X Term \X Read
          /\ still \subseteq Server \X Term \X Read \X Server
          /\ answered \subseteq Server \X Term \X Read

Init == /\ nodes = [p \in Server |-> InitNode(p)]
        /\ net = {}
        /\ asked = {}
        /\ still = {}
        /\ answered = {}

\* Server p takes event e, when that changes the server or sends a message
\* not yet in net.
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ asked' = IF r.node.sent > nodes[p].sent
                  THEN asked \cup {<<p, r.node.term, r.node.sent>>} ELSE asked
      /\ still' = CASE e.tag = "Check" ->
                       IF nodes[p].term = e.term
                       THEN still \cup {<<e.from, e.term, e.read, p>>} ELSE still
                   [] OTHER -> still
      /\ answered' = IF r.node.done > nodes[p].done
                     THEN answered \cup {<<p, r.node.term, r.node.done>>}
                     ELSE answered

Next == \E p \in Server :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
\* A majority, the leader included, was still in the leader's term when it
\* took the question of a confirmed read.
MajorityWasStillThere ==
  \A p \in Server, t \in Term, n \in Read : <<p, t, n>> \in answered =>
    IsMajority({q \in Server : q = p \/ <<p, t, n, q>> \in still})

\* A leader's reads began in its term: a new leader can read.
EndsWithItsTerm ==
  \A p \in Server : nodes[p].sent > 0 => <<p, nodes[p].term, nodes[p].sent>> \in asked
=============================================================================
