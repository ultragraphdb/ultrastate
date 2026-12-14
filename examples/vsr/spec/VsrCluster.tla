----------------------------- MODULE VsrCluster ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* N replicas of VsrReplica and the network between them.                  *)
(*                                                                         *)
(* net holds every message ever sent; a message is delivered by taking it  *)
(* from net, which keeps it. That models loss (never delivered),           *)
(* duplication and reordering. A crash is the replica's Crash event.       *)
(*                                                                         *)
(* committed is a history variable: each position's operation and the     *)
(* view of the replica that first committed it. A replica keeps no record  *)
(* of a commit it lost in a crash; section 8.1's claim needs one.          *)
(***************************************************************************)
EXTENDS VsrReplica

VARIABLES nodes, net, committed
vars == <<nodes, net, committed>>

Commitment == [op : Op, view : View]

Range(sq) == {sq[i] : i \in DOMAIN sq}

TypeOK == /\ nodes \in [Replica -> Node]
          /\ net \subseteq Message
          /\ committed \in BSeq(Commitment, MaxLog)

Init == /\ nodes = [i \in Replica |-> InitNode(i)]
        /\ net = {}
        /\ committed = <<>>

\* The entries of node s's log up to its commit-number past the history hist,
\* with s's view.
NewlyCommitted(s, hist) ==
  LET c == Min(s.commit, Len(s.log))
      h == Len(hist)
  IN  [t \in 1..(IF c > h THEN c - h ELSE 0) |->
         [op |-> s.log[h + t], view |-> s.view]]

\* Replica i takes event e, when that changes its state or sends a message
\* not yet in net. A step that changes nothing is left out: it adds no state,
\* and every property checked here allows stuttering.
Take(i, e) ==
  LET r == Step(nodes[i], e)
  IN  /\ r.node # nodes[i] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![i] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ committed' = committed \o NewlyCommitted(r.node, committed)

Next == \E i \in Replica :
          \/ \E e \in LocalEvent : Take(i, e)
          \/ \E m \in net : m.to = i /\ Take(i, m)

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(***************************************************************************)
(* The claims.                                                             *)
(***************************************************************************)

\* A commit-number counts entries of the log.
CommitInLog == \A i \in Replica : nodes[i].commit <= Len(nodes[i].log)

\* Prefix consistency: two replicas' committed entries agree at every
\* position.
CommittedAgree ==
  \A i, j \in Replica : \A n \in 1..MaxLog :
    (/\ n <= Min(nodes[i].commit, Len(nodes[i].log))
     /\ n <= Min(nodes[j].commit, Len(nodes[j].log)))
      => nodes[i].log[n] = nodes[j].log[n]

\* Section 8.1, across crashes: a replica's committed entries are those first
\* committed at their positions.
CommittedKept ==
  \A i \in Replica : \A n \in 1..Len(committed) :
    n <= Min(nodes[i].commit, Len(nodes[i].log))
      => nodes[i].log[n] = committed[n].op

\* Section 8.1: an operation committed in view v survives into every later
\* view at its position. A replica whose status is normal in a later view
\* holds it there; section 8.2 adds that this holds of a recovered replica.
CommittedSurvives ==
  \A i \in Replica : \A n \in 1..Len(committed) :
    (nodes[i].status = "normal" /\ committed[n].view < nodes[i].view)
      => n <= Len(nodes[i].log) /\ nodes[i].log[n] = committed[n].op
=============================================================================
