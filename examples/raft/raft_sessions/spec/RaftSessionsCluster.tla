------------------------- MODULE RaftSessionsCluster -------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* N servers of RaftSessions and the network between them.                 *)
(*                                                                         *)
(* net holds every message ever sent; a message is delivered by taking it  *)
(* from net, which keeps it. That models loss (never delivered),           *)
(* duplication and reordering.                                             *)
(*                                                                         *)
(* Three history variables hold what the claims speak of: log, the entries *)
(* in the order Raft committed them; ran and skipped, the indices of those *)
(* that took effect on some server, and of those that did not.             *)
(*                                                                         *)
(* agreed says that Raft kept its promise so far: every server applies the *)
(* same command at an index. Raft's claim StateMachineSafety is that       *)
(* promise.                                                                *)
(***************************************************************************)
EXTENDS RaftSessions, Sequences, BoundedSeq

VARIABLES nodes, net, log, ran, skipped, agreed
vars == <<nodes, net, log, ran, skipped, agreed>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

Command == [client : Client, serial : Serial]

TypeOK == /\ nodes \in [Server -> Node]
          /\ net \subseteq Message
          /\ log \in BSeq(Command, MaxIndex)
          /\ ran \subseteq 1..MaxIndex
          /\ skipped \subseteq 1..MaxIndex
          /\ agreed \in BOOLEAN

Init == /\ nodes = [p \in Server |-> InitNode(p)]
        /\ net = {}
        /\ log = <<>>
        /\ ran = {}
        /\ skipped = {}
        /\ agreed = TRUE

\* Server p takes event e, when that changes the server or sends a message
\* not yet in net.
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ log' = CASE e.tag = "Apply" ->
                      IF nodes[p].at = Len(log) /\ Len(log) < MaxIndex
                      THEN Append(log, [client |-> e.client, serial |-> e.serial])
                      ELSE log
                  [] OTHER -> log
      /\ ran' = IF r.node.at > nodes[p].at /\ r.node.run THEN ran \cup {r.node.at} ELSE ran
      /\ skipped' = CASE e.tag = "Apply" ->
                          IF r.node.at > nodes[p].at /\ ~ r.node.run
                          THEN skipped \cup {r.node.at} ELSE skipped
                      [] OTHER -> skipped
      /\ agreed' = CASE e.tag = "Apply" ->
                         /\ agreed
                         /\ nodes[p].at < Len(log) =>
                              log[nodes[p].at + 1] = [client |-> e.client, serial |-> e.serial]
                     [] OTHER -> agreed

Next == \E p \in Server :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
\* No command takes effect twice, however often the log holds it.
RunsOnce == agreed => \A i, j \in ran : log[i] = log[j] => i = j

\* An entry takes effect on every server that applies it, or on none.
SameEffect == agreed => ran \cap skipped = {}

\* Only an old command is skipped: one of the same client that is at least as
\* new took effect before it.
NothingLost ==
  agreed => \A i \in skipped : \E j \in ran :
    j < i /\ log[j].client = log[i].client /\ log[j].serial >= log[i].serial
=============================================================================
